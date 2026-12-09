//! Minimal read-only access to another process's memory (Windows only).
//!
//! The handle is opened with `PROCESS_QUERY_INFORMATION | PROCESS_VM_READ` and nothing else, so
//! this module cannot write to, suspend or inject into the target even by mistake.

use std::ffi::c_void;

type Handle = isize;

const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
const PROCESS_VM_READ: u32 = 0x0010;
const TH32CS_SNAPPROCESS: u32 = 0x2;
const INVALID_HANDLE: Handle = -1;

pub const MEM_COMMIT: u32 = 0x1000;
pub const MEM_IMAGE: u32 = 0x100_0000;
pub const MEM_MAPPED: u32 = 0x4_0000;
pub const PAGE_NOACCESS: u32 = 0x01;
pub const PAGE_GUARD: u32 = 0x100;
pub const PAGE_NOCACHE: u32 = 0x200;
pub const PAGE_WRITECOMBINE: u32 = 0x400;

#[repr(C)]
#[derive(Default, Clone, Copy)]
struct MemoryBasicInformation {
    base_address: usize,
    allocation_base: usize,
    allocation_protect: u32,
    partition_id: u16,
    _pad0: u16,
    region_size: usize,
    state: u32,
    protect: u32,
    kind: u32,
    _pad1: u32,
}

#[repr(C)]
struct ProcessEntry32W {
    size: u32,
    usage: u32,
    pid: u32,
    heap: usize,
    module: u32,
    threads: u32,
    parent: u32,
    priority: i32,
    flags: u32,
    exe: [u16; 260],
}

#[link(name = "kernel32")]
extern "system" {
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> Handle;
    fn CloseHandle(h: Handle) -> i32;
    fn VirtualQueryEx(h: Handle, addr: *const c_void, info: *mut MemoryBasicInformation, len: usize) -> usize;
    fn ReadProcessMemory(h: Handle, addr: *const c_void, buf: *mut c_void, len: usize, read: *mut usize) -> i32;
    fn CreateToolhelp32Snapshot(flags: u32, pid: u32) -> Handle;
    fn Process32FirstW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
    fn Process32NextW(snap: Handle, entry: *mut ProcessEntry32W) -> i32;
    fn GetLastError() -> u32;
}

/// One committed memory region of the target.
#[derive(Clone, Copy, Debug)]
pub struct Region {
    pub base: usize,
    pub size: usize,
    pub allocation_base: usize,
    pub protect: u32,
    pub kind: u32,
}

impl Region {
    pub fn kind_name(&self) -> &'static str {
        match self.kind {
            MEM_IMAGE => "image",
            MEM_MAPPED => "mapped",
            _ => "private",
        }
    }
}

pub struct Process {
    handle: Handle,
    pub pid: u32,
}

impl Process {
    /// Opens `pid` for querying and reading only.
    pub fn open_read_only(pid: u32) -> Result<Process, String> {
        let handle = unsafe { OpenProcess(PROCESS_QUERY_INFORMATION | PROCESS_VM_READ, 0, pid) };
        if handle == 0 {
            return Err(format!("cannot open process {pid} for reading (Windows error {})", unsafe { GetLastError() }));
        }
        Ok(Process { handle, pid })
    }

    /// All committed regions, in address order.
    pub fn regions(&self) -> Vec<Region> {
        let mut out = Vec::new();
        let mut addr = 0usize;
        loop {
            let mut info = MemoryBasicInformation::default();
            let n = unsafe {
                VirtualQueryEx(self.handle, addr as *const c_void, &mut info, std::mem::size_of::<MemoryBasicInformation>())
            };
            if n == 0 || info.region_size == 0 {
                break;
            }
            if info.state == MEM_COMMIT {
                out.push(Region {
                    base: info.base_address,
                    size: info.region_size,
                    allocation_base: info.allocation_base,
                    protect: info.protect,
                    kind: info.kind,
                });
            }
            match info.base_address.checked_add(info.region_size) {
                Some(next) if next > addr => addr = next,
                _ => break,
            }
        }
        out
    }

    /// Reads up to `buf.len()` bytes at `addr`; returns how many were read (0 on failure).
    pub fn read(&self, addr: usize, buf: &mut [u8]) -> usize {
        let mut got = 0usize;
        let ok = unsafe {
            ReadProcessMemory(self.handle, addr as *const c_void, buf.as_mut_ptr() as *mut c_void, buf.len(), &mut got)
        };
        if ok == 0 {
            0
        } else {
            got
        }
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.handle) };
    }
}

/// Process ids whose executable name matches `name`, ignoring case.
pub fn find_processes(name: &str) -> Vec<u32> {
    let mut pids = Vec::new();
    let snap = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snap == INVALID_HANDLE {
        return pids;
    }
    let mut e = ProcessEntry32W {
        size: std::mem::size_of::<ProcessEntry32W>() as u32,
        usage: 0,
        pid: 0,
        heap: 0,
        module: 0,
        threads: 0,
        parent: 0,
        priority: 0,
        flags: 0,
        exe: [0; 260],
    };
    let mut ok = unsafe { Process32FirstW(snap, &mut e) };
    while ok != 0 {
        let len = e.exe.iter().position(|&c| c == 0).unwrap_or(e.exe.len());
        if String::from_utf16_lossy(&e.exe[..len]).eq_ignore_ascii_case(name) {
            pids.push(e.pid);
        }
        ok = unsafe { Process32NextW(snap, &mut e) };
    }
    unsafe { CloseHandle(snap) };
    pids
}
