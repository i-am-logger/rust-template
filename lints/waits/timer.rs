//! A test that waits for a reply the code under test never sends, and fails only
//! when its timer runs out, beside a spin that polls for it and every other timed
//! wait and poll: clippy's `disallowed_methods` refuses each line marked `// banned`,
//! and no other.

use std::io;
use std::net::{SocketAddr, TcpStream, UdpSocket};
use std::os::unix::net::{UnixDatagram, UnixStream};
use std::process::Child;
use std::sync::mpsc::{self, Receiver};
use std::sync::{Condvar, Mutex};
use std::thread;
use std::time::Duration;

const PERIOD: Duration = Duration::from_secs(30);

#[test]
fn the_reply_arrives() {
    let (sender, replies) = mpsc::channel::<u8>();
    let _held = sender;
    assert!(replies.recv_timeout(PERIOD).is_ok()); // banned
}

pub fn waits(
    replies: &Receiver<u8>,
    ready: &(Mutex<bool>, Condvar),
    child: &mut Child,
    sockets: (&TcpStream, &UdpSocket, &UnixStream, &UnixDatagram),
    to: &SocketAddr,
) -> io::Result<()> {
    let (tcp, udp, unix, datagram) = sockets;
    let mut polled = replies.try_recv(); // banned
    while polled.is_err() {
        thread::yield_now();
        polled = replies.try_recv(); // banned
    }
    let _drained = replies.try_iter().count(); // banned
    let (lock, condvar) = ready;
    let guard = lock.lock().unwrap();
    let (guard, _) = condvar.wait_timeout(guard, PERIOD).unwrap(); // banned
    let _guard = condvar.wait_timeout_while(guard, PERIOD, |set| !*set); // banned
    thread::park_timeout(PERIOD); // banned
    thread::sleep(PERIOD); // banned
    let _exited = child.try_wait()?; // banned
    let _stream = TcpStream::connect_timeout(to, PERIOD)?; // banned
    tcp.set_read_timeout(Some(PERIOD))?; // banned
    tcp.set_write_timeout(Some(PERIOD))?; // banned
    udp.set_read_timeout(Some(PERIOD))?; // banned
    udp.set_write_timeout(Some(PERIOD))?; // banned
    unix.set_read_timeout(Some(PERIOD))?; // banned
    unix.set_write_timeout(Some(PERIOD))?; // banned
    datagram.set_read_timeout(Some(PERIOD))?; // banned
    datagram.set_write_timeout(Some(PERIOD))?; // banned
    Ok(())
}

#[expect(deprecated, reason = "the older names of the same timed waits")]
pub fn older_waits(ready: &(Mutex<bool>, Condvar)) {
    let (lock, condvar) = ready;
    thread::sleep_ms(30_000); // banned
    thread::park_timeout_ms(30_000); // banned
    let _guard = condvar.wait_timeout_ms(lock.lock().unwrap(), 30_000); // banned
}
