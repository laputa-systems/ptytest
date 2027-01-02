//! Report what a spawned program inherits, before Rust's runtime can change it: with
//! `no_main` nothing ignores `SIGPIPE`.
#![no_main]

use std::ffi::{CStr, c_char, c_int};
use std::io::Error;

#[unsafe(no_mangle)]
pub extern "C" fn main(argc: c_int, argv: *const *const c_char) -> c_int {
    let arguments: Vec<&[u8]> = (1..argc as usize)
        .map(|index| unsafe { CStr::from_ptr(*argv.add(index)) }.to_bytes())
        .collect();
    match arguments.as_slice() {
        [b"fd", descriptor] => match str::from_utf8(descriptor).map(str::parse::<c_int>) {
            Ok(Ok(descriptor)) if descriptor >= 0 => report_descriptor(descriptor),
            _ => return 2,
        },
        [b"sigpipe"] => report_sigpipe(),
        _ => return 2,
    }
    0
}

fn report_descriptor(descriptor: c_int) {
    let flags = unsafe { libc::fcntl(descriptor, libc::F_GETFD) };
    if flags >= 0 {
        println!("FD_OPEN {flags}");
    } else if Error::last_os_error().raw_os_error() == Some(libc::EBADF) {
        println!("FD_CLOSED");
    } else {
        println!("FD_ERR");
    }
}

fn report_sigpipe() {
    let mut current: libc::sigaction = unsafe { std::mem::zeroed() };
    if unsafe { libc::sigaction(libc::SIGPIPE, std::ptr::null(), &mut current) } != 0 {
        println!("SIGPIPE_ERR");
        return;
    }
    println!(
        "{}",
        match current.sa_sigaction {
            libc::SIG_DFL => "SIGPIPE_DFL",
            libc::SIG_IGN => "SIGPIPE_IGN",
            _ => "SIGPIPE_OTHER",
        }
    );
}
