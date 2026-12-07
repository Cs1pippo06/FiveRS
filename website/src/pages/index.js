import clsx from 'clsx';
import Link from '@docusaurus/Link';
import Layout from '@theme/Layout';
import CodeBlock from '@theme/CodeBlock';
import Heading from '@theme/Heading';

import PerformanceLight from '@site/../benchmarks/results/0.11.0-windows-light.svg';
import PerformanceDark from '@site/../benchmarks/results/0.11.0-windows-dark.svg';

import styles from './index.module.css';

const example = `use fivers::natives::server as natives;
use fivers::prelude::*;

#[fivers::main]
fn main() {
    let resource = natives::get_current_resource_name().unwrap_or_default();
    println!("{resource} started");
}

/// From Lua: TriggerEvent('my_script:hello', 'world')
#[fivers::event("my_script:hello")]
fn hello(who: String) {
    println!("hello {who}");
}

/// From Lua: exports.my_script:add(2, 3)
#[fivers::export]
fn add(a: i64, b: i64) -> i64 {
    a + b
}`;

const features = [
  {
    title: 'Next to Lua and JS',
    text: 'A Rust resource uses the same natives, events, exports, commands and state bags as a Lua one. Lua and Rust resources call each other without knowing what the other is written in.',
  },
  {
    title: 'In a sandbox',
    text: 'Scripts are WebAssembly modules run by Wasmtime, with limits on time and memory. A crash or an endless loop stops the script, not the server.',
  },
  {
    title: 'Faster scripts',
    text: 'The fastest of Lua, JS and Rust in every test: script logic up to 32 times faster than Lua, events, exports and serialization 2 to 4 times. oxmysql rewritten in Rust runs 2 to 5 times more queries per second, and ESX in Rust, a beta, runs its player methods up to 3 times faster.',
    link: {to: '/docs/performance', label: 'See the benchmarks'},
  },
];

export default function Home() {
  return (
    <Layout description="Write FiveM server scripts in Rust">
      <header className={clsx('hero hero--primary', styles.hero)}>
        <div className="container">
          <Heading as="h1" className="hero__title">
            FiveRS
          </Heading>
          <p className="hero__subtitle">Rust scripts for FiveM servers</p>
          <div className={styles.buttons}>
            <Link className="button button--secondary button--lg" to="/docs/server/installation">
              Install on a server
            </Link>
            <Link className="button button--secondary button--lg" to="/docs/scripting/getting-started">
              Write your first script
            </Link>
          </div>
        </div>
      </header>
      <main>
        <section className={styles.features}>
          <div className="container">
            <div className="row">
              {features.map((feature) => (
                <div key={feature.title} className={clsx('col col--4', styles.feature)}>
                  <Heading as="h3">{feature.title}</Heading>
                  <p>{feature.text}</p>
                  {feature.link && <Link to={feature.link.to}>{feature.link.label} →</Link>}
                </div>
              ))}
            </div>
          </div>
        </section>
        <div className={clsx('container', styles.code)}>
          <CodeBlock language="rust">{example}</CodeBlock>
        </div>
        <section className={clsx('container', styles.performance)}>
          <Heading as="h2">Performance</Heading>
          <p>
            The same operations, written in Lua, JS and Rust and timed in turns on the same server.
          </p>
          <PerformanceLight className={clsx(styles.chart, styles.chartLight)} role="img" />
          <PerformanceDark className={clsx(styles.chart, styles.chartDark)} role="img" />
          <p>
            <Link to="/docs/performance">The full results, what they mean and how to measure them →</Link>
          </p>
        </section>
      </main>
    </Layout>
  );
}
