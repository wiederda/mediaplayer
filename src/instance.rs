//! Windows single-instance-Dateiübergabe über eine lokale Named Pipe.
use std::ffi::c_void;
use std::os::windows::ffi::OsStrExt;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver};
use std::thread;

const PIPE: &str = r"\\.\pipe\MediaPlayer.OpenFile.01";
const ERROR_ALREADY_EXISTS: u32 = 183;
const ERROR_PIPE_CONNECTED: u32 = 535;
const INVALID_HANDLE_VALUE: Handle = -1isize as Handle;
type Handle = *mut c_void;

#[link(name = "kernel32")]
unsafe extern "system" {
    fn CreateMutexW(attributes: *const c_void, owner: i32, name: *const u16) -> Handle;
    fn GetLastError() -> u32;
    fn CreateNamedPipeW(name: *const u16, open_mode: u32, pipe_mode: u32, instances: u32, out_size: u32, in_size: u32, timeout: u32, attributes: *const c_void) -> Handle;
    fn ConnectNamedPipe(pipe: Handle, overlapped: *mut c_void) -> i32;
    fn DisconnectNamedPipe(pipe: Handle) -> i32;
    fn CreateFileW(name: *const u16, access: u32, share: u32, attributes: *mut c_void, creation: u32, flags: u32, template: Handle) -> Handle;
    fn WaitNamedPipeW(name: *const u16, timeout: u32) -> i32;
    fn ReadFile(handle: Handle, buffer: *mut c_void, count: u32, read: *mut u32, overlapped: *mut c_void) -> i32;
    fn WriteFile(handle: Handle, buffer: *const c_void, count: u32, written: *mut u32, overlapped: *mut c_void) -> i32;
    fn CloseHandle(handle: Handle) -> i32;
}

pub enum Start { Primary { initial_files: Vec<PathBuf>, incoming_files: Receiver<Vec<PathBuf>> }, Forwarded }

pub fn start(args: Vec<PathBuf>) -> Start {
    let mutex_name = wide("Local\\MediaPlayer.SingleInstance.01");
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 0, mutex_name.as_ptr()) };
    if !mutex.is_null() && unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        let payload = args.iter().map(|path| path.to_string_lossy().into_owned()).collect::<Vec<_>>();
        let bytes = serde_json::to_vec(&payload).unwrap_or_default();
        let pipe_name = wide(PIPE);
        // The primary instance can own the mutex a moment before its UI and
        // pipe listener are ready. Retry instead of silently dropping the open.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(10);
        loop {
            unsafe { WaitNamedPipeW(pipe_name.as_ptr(), 250); }
            let handle = unsafe { CreateFileW(pipe_name.as_ptr(), 0x40000000, 0, std::ptr::null_mut(), 3, 0, std::ptr::null_mut()) };
            if handle != INVALID_HANDLE_VALUE && !handle.is_null() {
                let mut written = 0;
                let sent = unsafe { WriteFile(handle, bytes.as_ptr().cast(), bytes.len() as u32, &mut written, std::ptr::null_mut()) } != 0
                    && written as usize == bytes.len();
                unsafe { CloseHandle(handle); }
                if sent { return Start::Forwarded; }
            }
            if std::time::Instant::now() >= deadline { return Start::Forwarded; }
            thread::sleep(std::time::Duration::from_millis(40));
        }
    }
    let (sender, receiver) = mpsc::channel();
    // Create the first pipe before returning to main(), so it is available
    // before eframe starts initializing the window.
    let first_pipe = create_pipe() as usize;
    thread::spawn(move || {
        let mut pipe = first_pipe as Handle;
        loop {
            if pipe == INVALID_HANDLE_VALUE || pipe.is_null() { break; }
            let connect_result = unsafe { ConnectNamedPipe(pipe, std::ptr::null_mut()) };
            let connected = connect_result != 0 || unsafe { GetLastError() } == ERROR_PIPE_CONNECTED;
            if connected {
                let mut bytes = vec![0u8; 65536];
                let mut read = 0;
                if unsafe { ReadFile(pipe, bytes.as_mut_ptr().cast(), bytes.len() as u32, &mut read, std::ptr::null_mut()) } != 0 {
                    bytes.truncate(read as usize);
                    if let Ok(paths) = serde_json::from_slice::<Vec<String>>(&bytes) {
                        let paths = paths.into_iter().map(PathBuf::from).collect();
                        let _ = sender.send(paths);
                    }
                }
                unsafe { DisconnectNamedPipe(pipe); }
            }
            unsafe { CloseHandle(pipe); }
            pipe = create_pipe();
        }
    });
    Start::Primary { initial_files: args.into_iter().filter(|path| path.is_file()).collect(), incoming_files: receiver }
}

fn create_pipe() -> Handle {
        let pipe_name = wide(PIPE);
    unsafe { CreateNamedPipeW(pipe_name.as_ptr(), 0x00000003, 0x00000006, 255, 65536, 65536, 0, std::ptr::null()) }
}

fn wide(value: &str) -> Vec<u16> { std::ffi::OsStr::new(value).encode_wide().chain(Some(0)).collect() }
