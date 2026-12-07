// SPDX-License-Identifier: GPL-3.0-only
//! The database, through the exports of oxmysql, as the MySQL library of
//! oxmysql calls them: `exports.oxmysql:prepare(query, parameters, cb,
//! resource, true)`. Either oxmysql works: the JS original or FiveRS oxmysql.

use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use fivers::prelude::*;
use fivers::{msgpack, Callback, Value};

pub struct Slot {
    result: Option<Result<Value, String>>,
    waker: Option<Waker>,
}

/// The result that a callback gives later.
pub struct Pending(Rc<RefCell<Slot>>);

impl Future for Pending {
    type Output = Result<Value, String>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut slot = self.0.borrow_mut();
        match slot.result.take() {
            Some(result) => Poll::Ready(result),
            None => {
                slot.waker = Some(cx.waker().clone());
                Poll::Pending
            }
        }
    }
}

pub fn pending() -> (Pending, Rc<RefCell<Slot>>) {
    let slot = Rc::new(RefCell::new(Slot {
        result: None,
        waker: None,
    }));
    (Pending(slot.clone()), slot)
}

pub fn resolve(slot: &Rc<RefCell<Slot>>, result: Result<Value, String>) {
    let waker = {
        let mut s = slot.borrow_mut();
        if s.result.is_some() {
            return;
        }
        s.result = Some(result);
        s.waker.take()
    };
    if let Some(waker) = waker {
        waker.wake();
    }
}

/// Calls a method of oxmysql (`query`, `single`, `scalar`, `prepare`,
/// `update`, `insert`) and gives its result, or the error of the query.
pub fn call(method: &str, query: &str, parameters: Value) -> Pending {
    call_with(method, crate::lua::s(query), parameters)
}

/// [`call`] with a query that is not text, such as the list of a transaction.
pub fn call_with(method: &str, query: Value, parameters: Value) -> Pending {
    let (future, slot) = pending();
    let reply = slot.clone();
    let callback = Callback::raw(move |args| {
        let values: Vec<Value> = msgpack::unpack(args).map_err(|e| e.to_string())?;
        let mut values = values.into_iter();
        let result = values.next().unwrap_or(Value::Nil);
        let error = values.next().unwrap_or(Value::Nil);
        if error.is_nil() || error == Value::Boolean(false) {
            resolve(&reply, Ok(result));
        } else {
            resolve(&reply, Err(crate::lua::tostring(&error)));
        }
        Ok(vec![0x90])
    });
    let resource = crate::resource();
    let sent = exports::call_export::<_, Value>(
        "oxmysql",
        method,
        &(query, parameters, callback, resource.as_str(), true),
    );
    if let Err(e) = sent {
        resolve(&slot, Err(e.to_string()));
    }
    future
}

/// `MySQL.ready`: waits for oxmysql to connect to the database.
pub async fn ready() {
    while fivers::natives::server::get_resource_state("oxmysql").as_deref() != Some("started") {
        wait(100).await;
    }
    let _ = exports::call_export_async::<_, Value>("oxmysql", "awaitConnection", &()).await;
}
