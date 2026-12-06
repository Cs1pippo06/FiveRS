//! The connection pool, as mysql2's: up to `connectionLimit` connections
//! (10 by default), idle ones reused, callers queued when all are busy.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use crate::conn::{Conn, Error, Opts, Result};

#[derive(Default)]
struct Waiter {
    conn: Option<Conn>,
    /// Set when the waiter may open a connection itself.
    may_connect: bool,
    waker: Option<Waker>,
}

struct State {
    opts: Opts,
    /// Run on every new connection.
    init_sql: String,
    limit: usize,
    idle: Vec<Conn>,
    total: usize,
    waiters: VecDeque<Rc<RefCell<Waiter>>>,
}

thread_local! {
    static POOL: RefCell<Option<State>> = const { RefCell::new(None) };
}

pub fn init(opts: Opts, init_sql: String, limit: usize) {
    POOL.with(|p| {
        *p.borrow_mut() = Some(State {
            opts,
            init_sql,
            limit: limit.max(1),
            idle: Vec::new(),
            total: 0,
            waiters: VecDeque::new(),
        })
    });
}

pub fn is_ready() -> bool {
    POOL.with(|p| p.borrow().is_some())
}

struct Wait(Rc<RefCell<Waiter>>);

impl Future for Wait {
    type Output = ();
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let mut w = self.0.borrow_mut();
        if w.conn.is_some() || w.may_connect {
            Poll::Ready(())
        } else {
            w.waker = Some(cx.waker().clone());
            Poll::Pending
        }
    }
}

enum Next {
    Got(Conn),
    Connect(Opts, String),
    Wait(Rc<RefCell<Waiter>>),
}

async fn open(opts: Opts, init_sql: String) -> Result<Conn> {
    let result = async {
        let mut conn = Conn::connect(&opts).await?;
        if !init_sql.is_empty() {
            conn.exec(&init_sql).await?;
        }
        Ok(conn)
    }
    .await;
    if result.is_err() {
        // The slot taken for it is free again.
        POOL.with(|p| {
            if let Some(state) = p.borrow_mut().as_mut() {
                state.total -= 1;
                wake_one_for_connect(state);
            }
        });
    }
    result
}

fn wake_one_for_connect(state: &mut State) {
    if let Some(w) = state.waiters.pop_front() {
        state.total += 1;
        let mut w = w.borrow_mut();
        w.may_connect = true;
        if let Some(waker) = w.waker.take() {
            waker.wake();
        }
    }
}

/// A connection of the pool; it goes back when dropped.
pub struct Pooled(Option<Conn>);

impl std::ops::Deref for Pooled {
    type Target = Conn;
    fn deref(&self) -> &Conn {
        self.0.as_ref().expect("connection")
    }
}

impl std::ops::DerefMut for Pooled {
    fn deref_mut(&mut self) -> &mut Conn {
        self.0.as_mut().expect("connection")
    }
}

impl Drop for Pooled {
    fn drop(&mut self) {
        if let Some(conn) = self.0.take() {
            release(conn);
        }
    }
}

pub async fn get() -> Result<Pooled> {
    loop {
        let next = POOL.with(|p| {
            let mut p = p.borrow_mut();
            let Some(state) = p.as_mut() else {
                return Err(Error::Io("the database pool is not ready".into()));
            };
            if let Some(conn) = state.idle.pop() {
                return Ok(Next::Got(conn));
            }
            if state.total < state.limit {
                state.total += 1;
                return Ok(Next::Connect(state.opts.clone(), state.init_sql.clone()));
            }
            let w = Rc::new(RefCell::new(Waiter::default()));
            state.waiters.push_back(w.clone());
            Ok(Next::Wait(w))
        })?;
        match next {
            Next::Got(conn) => return Ok(Pooled(Some(conn))),
            Next::Connect(opts, init) => return open(opts, init).await.map(|c| Pooled(Some(c))),
            Next::Wait(w) => {
                Wait(w.clone()).await;
                let (conn, may_connect) = {
                    let mut w = w.borrow_mut();
                    (w.conn.take(), w.may_connect)
                };
                if let Some(conn) = conn {
                    return Ok(Pooled(Some(conn)));
                }
                if may_connect {
                    let (opts, init) = POOL.with(|p| {
                        let p = p.borrow();
                        let s = p.as_ref().expect("pool");
                        (s.opts.clone(), s.init_sql.clone())
                    });
                    return open(opts, init).await.map(|c| Pooled(Some(c)));
                }
            }
        }
    }
}

fn release(conn: Conn) {
    POOL.with(|p| {
        let mut p = p.borrow_mut();
        let Some(state) = p.as_mut() else { return };
        if conn.broken {
            state.total -= 1;
            wake_one_for_connect(state);
            return;
        }
        match state.waiters.pop_front() {
            Some(w) => {
                let mut w = w.borrow_mut();
                w.conn = Some(conn);
                if let Some(waker) = w.waker.take() {
                    waker.wake();
                }
            }
            None => state.idle.push(conn),
        }
    });
}
