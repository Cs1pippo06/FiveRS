//! TCP connections (ABI 1.1).
//!
//! A script may connect only to the addresses the server owner lists in the
//! convar `wasm_allowConnect`, such as `127.0.0.1:3306`; with the convar
//! empty, the default, every connection is refused. The host runs the
//! connections on the event loop of the server's main thread and ticks the
//! resource as soon as one of them has data, so a task that awaits a read
//! goes on within the same iteration of the loop, not at the next 50 ms tick.
//!
//! ```no_run
//! use fivers::net::TcpStream;
//!
//! # async fn example() -> fivers::Result<()> {
//! let mut stream = TcpStream::connect("127.0.0.1:6379")?;
//! stream.write_all(b"PING\r\n").await?;
//! let mut reply = [0u8; 64];
//! let count = stream.read(&mut reply).await?;
//! println!("{}", String::from_utf8_lossy(&reply[..count]));
//! # Ok(())
//! # }
//! ```

use std::cell::RefCell;
use std::future::poll_fn;
use std::task::{Poll, Waker};

use crate::error::{Error, Result};

thread_local! {
    /// Tasks that wait for a connection: they try again on every tick.
    static WAITING: RefCell<Vec<Waker>> = const { RefCell::new(Vec::new()) };
}

/// Wakes the tasks that wait for a connection. Called when a tick starts:
/// the host ticks the resource when a connection has news.
pub(crate) fn wake_waiting() {
    let wakers = WAITING.with(|waiting| std::mem::take(&mut *waiting.borrow_mut()));
    for waker in wakers {
        waker.wake();
    }
}

/// Whether a task waits for a connection.
// Called by the exports of the host, which only exist on wasm.
#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
pub(crate) fn any_waiting() -> bool {
    WAITING.with(|waiting| !waiting.borrow().is_empty())
}

fn wait_for(waker: &Waker) {
    WAITING.with(|waiting| {
        let mut waiting = waiting.borrow_mut();
        if !waiting.iter().any(|w| w.will_wake(waker)) {
            waiting.push(waker.clone());
        }
    });
}

fn clamp(len: usize) -> i32 {
    len.min(i32::MAX as usize) as i32
}

/// A TCP connection. Dropping it closes it.
#[derive(Debug)]
pub struct TcpStream {
    handle: i32,
}

impl TcpStream {
    /// Starts connecting to `addr`, written `host:port` (`[ipv6]:port` for an
    /// IPv6 address). The address must be listed in the convar
    /// `wasm_allowConnect`. The call returns at once: data written before the
    /// connection is made is sent once it is, and a failure to resolve or
    /// connect is the error of the next read or write.
    pub fn connect(addr: &str) -> Result<TcpStream> {
        // SAFETY: the span is the bytes of `addr`.
        let handle = unsafe { fivers_sys::tcp_connect(addr.as_ptr(), clamp(addr.len())) };
        if handle < 0 {
            return Err(Error::from_status(handle));
        }
        Ok(TcpStream { handle })
    }

    /// Reads the bytes received so far, up to `buf.len()`, without waiting:
    /// `None` when none have arrived yet, `Some(0)` once the peer closed the
    /// connection and every byte was read.
    pub fn try_read(&mut self, buf: &mut [u8]) -> Result<Option<usize>> {
        // SAFETY: the span is `buf`, writable.
        let count =
            unsafe { fivers_sys::tcp_read(self.handle, buf.as_mut_ptr(), clamp(buf.len())) };
        match count {
            fivers_sys::ERR_WOULD_BLOCK => Ok(None),
            count if count < 0 => Err(Error::from_status(count)),
            count => Ok(Some(count as usize)),
        }
    }

    /// Waits for received bytes and copies up to `buf.len()` of them to `buf`.
    /// Returns their count, 0 once the peer closed the connection.
    pub async fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        poll_fn(|cx| match self.try_read(buf) {
            Ok(Some(count)) => Poll::Ready(Ok(count)),
            Ok(None) => {
                wait_for(cx.waker());
                Poll::Pending
            }
            Err(error) => Poll::Ready(Err(error)),
        })
        .await
    }

    /// Queues `buf` for sending without waiting. Returns `false`, sending
    /// nothing, when the connection has too much queued already (16 MiB).
    pub fn try_write(&mut self, buf: &[u8]) -> Result<bool> {
        // SAFETY: the span is `buf`.
        let count = unsafe { fivers_sys::tcp_write(self.handle, buf.as_ptr(), clamp(buf.len())) };
        match count {
            fivers_sys::ERR_WOULD_BLOCK => Ok(false),
            count if count < 0 => Err(Error::from_status(count)),
            _ => Ok(true),
        }
    }

    /// Queues all of `buf` for sending, waiting while the connection has too
    /// much queued already.
    pub async fn write_all(&mut self, buf: &[u8]) -> Result<()> {
        for chunk in buf.chunks(i32::MAX as usize) {
            poll_fn(|cx| match self.try_write(chunk) {
                Ok(true) => Poll::Ready(Ok(())),
                Ok(false) => {
                    wait_for(cx.waker());
                    Poll::Pending
                }
                Err(error) => Poll::Ready(Err(error)),
            })
            .await?;
        }
        Ok(())
    }
}

impl Drop for TcpStream {
    fn drop(&mut self) {
        // SAFETY: no pointers.
        unsafe {
            fivers_sys::tcp_close(self.handle);
        }
    }
}
