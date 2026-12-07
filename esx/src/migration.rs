// SPDX-License-Identifier: GPL-3.0-only
//! The migrations of the database (server/migration/*): each version runs
//! once, as the KVP `esx_migration:<version>` records, in the order of the
//! versions and of the names. The helpers of `xLib.schema` stay in Lua.

use fivers::natives::server as natives;
use fivers::prelude::*;
use fivers::Value;

use crate::bridge::get_bridge;
use crate::lua::{self, get, s, str_of, tostring, truthy, Num};
use crate::{db, session};

type Migration = fn() -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<bool, String>>>>;

/// The versions and their migrations, already in order.
/// A version, whether it runs only once, and its migrations by name.
type Version = (&'static str, bool, &'static [(&'static str, Migration)]);

const MIGRATIONS: &[Version] = &[
    (
        "v1.13.3",
        true,
        &[("ssn", || Box::pin(migrate_ssn_schema()))],
    ),
    (
        "v1.13.5",
        true,
        &[("jobTypes", || Box::pin(job_types_v1135()))],
    ),
    (
        "v1.14.2",
        true,
        &[
            ("billingTargetLength", || {
                Box::pin(widen_varchar("billing", "target", 60))
            }),
            ("multicharDeleteIndexes", || {
                Box::pin(multichar_delete_indexes())
            }),
            ("rentedVehiclesOwnerLength", || {
                Box::pin(widen_varchar("rented_vehicles", "owner", 60))
            }),
        ],
    ),
    // v1.16.0 runs at each start: its migrations check what they change.
    (
        "v1.16.0",
        false,
        &[
            ("addonCompatibility", || Box::pin(addon_compatibility())),
            ("jobTypes", || Box::pin(job_types())),
            ("ssn", || Box::pin(migrate_ssn_schema())),
        ],
    ),
];

fn kvp_key(version: &str) -> String {
    format!("esx_migration:{version}")
}

/// A function of `xLib.schema`, which waits for the database.
async fn schema(name: &str, args: &[Value]) -> Result<Value, String> {
    let mut all = vec![s(name)];
    all.extend_from_slice(args);
    get_bridge()
        .schema
        .call_async::<_, Value>(&all)
        .await
        .map_err(|e| e.to_string())
}

async fn widen_varchar(table: &str, column: &str, length: i64) -> Result<bool, String> {
    let changed = schema("widenVarchar", &[s(table), s(column), Value::from(length)]).await?;
    Ok(truthy(&changed))
}

fn count(value: &Value) -> f64 {
    Num::parse(value).map(Num::f).unwrap_or(f64::NAN)
}

async fn job_types_v1135() -> Result<bool, String> {
    let tag = "^4[esx_migration:v1.13.5:jobTypes]^7";
    println!("{tag} Adding job type column to jobs table.");
    let col = db::call(
        "scalar",
        "\n    SELECT COUNT(*)\n    FROM INFORMATION_SCHEMA.COLUMNS\n    WHERE TABLE_SCHEMA = DATABASE()\n      AND TABLE_NAME = 'jobs'\n      AND COLUMN_NAME = 'type'\n  ",
        lua::empty(),
    )
    .await?;
    if count(&col) != 0.0 {
        println!("{tag} Column already exists, migration not needed.");
        return Ok(false);
    }
    println!("{tag} Column not found, altering jobs table.");
    db::call(
        "update",
        "\n      ALTER TABLE `jobs`\n        ADD COLUMN `type` VARCHAR(50) NOT NULL DEFAULT 'civ' AFTER `label`\n    ",
        lua::empty(),
    )
    .await?;
    println!("{tag} Migration complete.");
    Ok(true)
}

const DELETE_TARGETS: [(&str, &str); 7] = [
    ("billing", "identifier"),
    ("owned_vehicles", "owner"),
    ("user_licenses", "owner"),
    ("society_moneywash", "identifier"),
    ("addon_account_data", "owner"),
    ("addon_inventory_items", "owner"),
    ("datastore_data", "owner"),
];

async fn multichar_delete_indexes() -> Result<bool, String> {
    let tag = "^4[esx_migration:v1.14.2:multicharDeleteIndexes]^7";
    println!("{tag} Indexing character deletion columns.");
    for (table, column) in DELETE_TARGETS {
        let exists = db::call(
            "scalar",
            "\n      SELECT COUNT(*)\n      FROM INFORMATION_SCHEMA.TABLES\n      WHERE TABLE_SCHEMA = DATABASE()\n        AND TABLE_NAME = ?\n    ",
            Value::Array(vec![s(table)]),
        )
        .await?;
        if count(&exists) == 0.0 {
            continue;
        }
        let leading = db::call(
            "scalar",
            "\n        SELECT COUNT(*)\n        FROM INFORMATION_SCHEMA.STATISTICS\n        WHERE TABLE_SCHEMA = DATABASE()\n          AND TABLE_NAME = ?\n          AND COLUMN_NAME = ?\n          AND SEQ_IN_INDEX = 1\n      ",
            Value::Array(vec![s(table), s(column)]),
        )
        .await?;
        if count(&leading) == 0.0 {
            db::call(
                "update",
                &format!("CREATE INDEX `esx_{table}_{column}` ON `{table}` (`{column}`)"),
                lua::empty(),
            )
            .await?;
            println!("{tag} Indexed ^5{table}.{column}^7.");
        }
    }
    println!("{tag} Migration complete.");
    Ok(false)
}

async fn job_types() -> Result<bool, String> {
    let changed = schema(
        "ensureColumn",
        &[
            s("jobs"),
            s("type"),
            s("VARCHAR(50) NOT NULL DEFAULT 'civ' AFTER `label`"),
        ],
    )
    .await?;
    Ok(truthy(&changed))
}

fn identifier(value: &str) -> String {
    format!("`{}`", value.replace('`', "``"))
}

async fn addon_compatibility() -> Result<bool, String> {
    widen_varchar("billing", "target", 60).await?;
    widen_varchar("rented_vehicles", "owner", 60).await?;
    for (table, column) in DELETE_TARGETS {
        if !truthy(&schema("column", &[s(table), s(column)]).await?) {
            continue;
        }
        let indexed = db::call(
            "scalar",
            "\n                SELECT COUNT(*) FROM information_schema.STATISTICS\n                WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = ? AND COLUMN_NAME = ?\n                    AND SEQ_IN_INDEX = 1 AND SUB_PART IS NULL\n            ",
            Value::Array(vec![s(table), s(column)]),
        )
        .await?;
        if indexed.is_nil() {
            return Err("Unable to inspect character deletion indexes".into());
        }
        if count(&indexed) == 0.0 {
            db::call(
                "query",
                &format!(
                    "CREATE INDEX {} ON {} ({})",
                    identifier(&format!("esx_1160_{table}_{column}")),
                    identifier(table),
                    identifier(column)
                ),
                lua::empty(),
            )
            .await?;
        }
    }
    Ok(false)
}

/// SSNs for a batch of users, none of them in the database already.
async fn prepare_ssn_batch(users: &[Value]) -> Result<Vec<Value>, String> {
    let mut generated = std::collections::HashSet::new();
    let mut parameters: Vec<(String, Value)> = users
        .iter()
        .map(|u| {
            (
                String::new(),
                get(u, "identifier").cloned().unwrap_or(Value::Nil),
            )
        })
        .collect();
    let mut pending: Vec<usize> = (0..users.len()).collect();
    while !pending.is_empty() {
        let mut candidates = Vec::new();
        for &index in &pending {
            let ssn = loop {
                let ssn = session::ssn_candidate();
                if generated.insert(ssn.clone()) {
                    break ssn;
                }
            };
            parameters[index].0 = ssn.clone();
            candidates.push(s(ssn));
        }
        let placeholders = vec!["?"; candidates.len()].join(", ");
        let existing = db::call(
            "query",
            &format!("SELECT `ssn` FROM `users` WHERE `ssn` IN ({placeholders})"),
            Value::Array(candidates),
        )
        .await?;
        if !matches!(existing, Value::Array(_) | Value::Map(_)) {
            return Err("Unable to check SSN batch uniqueness".into());
        }
        let collisions: Vec<String> = lua::ipairs(&existing)
            .into_iter()
            .filter_map(|row| get(row, "ssn").map(tostring))
            .collect();
        pending = (0..parameters.len())
            .filter(|&i| collisions.contains(&parameters[i].0))
            .collect();
    }
    Ok(parameters
        .into_iter()
        .map(|(ssn, id)| Value::Array(vec![s(ssn), id]))
        .collect())
}

/// `Core.MigrateSSNSchema()`.
async fn migrate_ssn_schema() -> Result<bool, String> {
    schema(
        "ensureColumn",
        &[
            s("users"),
            s("ssn"),
            s("VARCHAR(11) NULL DEFAULT NULL AFTER `identifier`"),
        ],
    )
    .await?;
    let column = schema("column", &[s("users"), s("ssn")]).await?;
    let data_type = get(&column, "DATA_TYPE").and_then(str_of);
    let length = get(&column, "CHARACTER_MAXIMUM_LENGTH").map(count);
    if data_type != Some("varchar") || length != Some(11.0) {
        return Err(
            "users.ssn must be VARCHAR(11); migration stopped without replacing existing SSNs"
                .into(),
        );
    }
    let duplicates = db::call(
        "scalar",
        "\n        SELECT EXISTS(SELECT 1 FROM `users` WHERE `ssn` IS NOT NULL\n            GROUP BY `ssn` HAVING COUNT(*) > 1)\n    ",
        lua::empty(),
    )
    .await?;
    if duplicates.is_nil() || count(&duplicates) != 0.0 {
        return Err("Duplicate SSNs found; repair duplicates before restarting es_extended".into());
    }
    let indexed = db::call(
        "scalar",
        "\n        SELECT COUNT(*) FROM (\n            SELECT INDEX_NAME FROM information_schema.STATISTICS\n            WHERE TABLE_SCHEMA = DATABASE() AND TABLE_NAME = 'users' AND NON_UNIQUE = 0\n            GROUP BY INDEX_NAME\n            HAVING COUNT(*) = 1 AND MAX(COLUMN_NAME) = 'ssn' AND SUM(SUB_PART IS NOT NULL) = 0\n        ) AS ssn_unique_keys\n    ",
        lua::empty(),
    )
    .await?;
    if indexed.is_nil() {
        return Err("Unable to inspect SSN indexes".into());
    }
    if count(&indexed) == 0.0 {
        db::call(
            "query",
            "ALTER TABLE `users` ADD UNIQUE KEY `uq_users_ssn_1160` (`ssn`)",
            lua::empty(),
        )
        .await?;
    }

    const BATCH: usize = 500;
    let mut last: Option<Value> = None;
    let mut repaired = false;
    loop {
        let mut query = String::from("SELECT `identifier` FROM `users` WHERE `ssn` IS NULL");
        let mut values = Vec::new();
        if let Some(last) = &last {
            query.push_str(" AND `identifier` > ?");
            values.push(last.clone());
        }
        query.push_str(" ORDER BY `identifier` LIMIT ?");
        values.push(Value::from(BATCH as i64));
        let users = db::call("query", &query, Value::Array(values)).await?;
        let Value::Array(users) = users else {
            if lua::len(&users) == 0 && matches!(users, Value::Map(_)) {
                break;
            }
            return Err("Unable to read users without SSNs".into());
        };
        if users.is_empty() {
            break;
        }
        let parameters = prepare_ssn_batch(&users).await?;
        let saved = db::call(
            "prepare",
            "UPDATE `users` SET `ssn` = ? WHERE `identifier` = ? AND `ssn` IS NULL",
            Value::Array(parameters),
        )
        .await?;
        if !truthy(&saved) {
            return Err("Unable to persist SSN batch".into());
        }
        repaired = true;
        last = users.last().and_then(|u| get(u, "identifier")).cloned();
        if users.len() < BATCH {
            break;
        }
    }

    if get(&column, "IS_NULLABLE").and_then(str_of) != Some("NO")
        || get(&column, "COLUMN_DEFAULT").is_some_and(|d| !d.is_nil())
    {
        db::call(
            "query",
            "ALTER TABLE `users` MODIFY COLUMN `ssn` VARCHAR(11) NOT NULL",
            lua::empty(),
        )
        .await?;
    }
    Ok(repaired)
}

/// Runs the migrations that did not run yet. A migration that fails stops
/// the others, as the error of the Lua original stops its script.
pub async fn run() {
    let mut ran = 0;
    let mut restart = false;
    for (version, once, migrations) in MIGRATIONS {
        if *once && natives::get_resource_kvp_int(kvp_key(version)) == 1 {
            continue;
        }
        let log_key = format!("esx_migration:{version}:success_logged");
        let log = natives::get_resource_kvp_int(log_key.as_str()) != 1;
        if log {
            println!("^4[INFO]^7 Running migrations for ESX version {version}");
        }
        for (name, migration) in migrations.iter() {
            match migration().await {
                Ok(needs_restart) => restart |= needs_restart,
                Err(e) => {
                    println!(
                        "^1SCRIPT ERROR: ^1[ERROR]^7 Failed migration ^4['{version}.{name}']^7: {e}^7"
                    );
                    return;
                }
            }
        }
        natives::set_resource_kvp_int(kvp_key(version), 1);
        if log {
            println!("^2[SUCCESS]^7 Successfully completed migrations for ESX version {version}");
            natives::set_resource_kvp_int(log_key.as_str(), 1);
        }
        ran += 1;
    }
    if !restart {
        return;
    }
    loop {
        println!(
            "^4[INFO]^7 Ran migrations for {ran} ESX version(s). ^1Server restart required!^7"
        );
        wait(500).await;
    }
}

/// The console command `resetmigrations`.
pub fn register() {
    let _ = commands::register_command("resetmigrations", false, |source: i32| {
        if source > 0 {
            println!("^1[ERROR]^7 This command can only be run from the server console.");
            return;
        }
        for (version, _, _) in MIGRATIONS {
            natives::delete_resource_kvp(kvp_key(version));
            natives::delete_resource_kvp(format!("esx_migration:{version}:success_logged"));
        }
        println!("^2[SUCCESS]^7 Reset all migrations. This will re-run all migrations on the next server start.");
    });
}
