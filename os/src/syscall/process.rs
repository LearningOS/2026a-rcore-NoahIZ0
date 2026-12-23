//! Process management syscalls
use crate::{
    mm::translated_user_buffer,
    task::{
        change_program_brk, current_user_token, exit_current_and_run_next, get_syscall_count,
        mmap_current, munmap_current, suspend_current_and_run_next,
    },
    timer::get_time_us,
};

#[repr(C)]
#[derive(Debug)]
pub struct TimeVal {
    pub sec: usize,
    pub usec: usize,
}

/// task exits and submit an exit code
pub fn sys_exit(_exit_code: i32) -> ! {
    trace!("kernel: sys_exit");
    exit_current_and_run_next();
    panic!("Unreachable in sys_exit!");
}

/// current task gives up resources for other tasks
pub fn sys_yield() -> isize {
    trace!("kernel: sys_yield");
    suspend_current_and_run_next();
    0
}

/// Get the current time as seconds and microseconds.
pub fn sys_get_time(ts: *mut TimeVal, _tz: usize) -> isize {
    trace!("kernel: sys_get_time");
    let us = get_time_us();
    let time_val = TimeVal {
        sec: us / 1_000_000,
        usec: us % 1_000_000,
    };
    let bytes = unsafe {
        core::slice::from_raw_parts(
            &time_val as *const TimeVal as *const u8,
            core::mem::size_of::<TimeVal>(),
        )
    };
    let Some(buffers) =
        translated_user_buffer(current_user_token(), ts as *const u8, bytes.len(), true)
    else {
        return -1;
    };
    let mut offset = 0;
    for buffer in buffers {
        let len = buffer.len();
        buffer.copy_from_slice(&bytes[offset..offset + len]);
        offset += len;
    }
    0
}

/// Trace user memory or syscall counts.
pub fn sys_trace(trace_request: usize, id: usize, data: usize) -> isize {
    trace!("kernel: sys_trace");
    match trace_request {
        0 => {
            let Some(buffers) =
                translated_user_buffer(current_user_token(), id as *const u8, 1, false)
            else {
                return -1;
            };
            buffers[0][0] as isize
        }
        1 => {
            let Some(mut buffers) =
                translated_user_buffer(current_user_token(), id as *const u8, 1, true)
            else {
                return -1;
            };
            buffers[0][0] = data as u8;
            0
        }
        2 => get_syscall_count(id) as isize,
        _ => -1,
    }
}

/// Map anonymous memory.
pub fn sys_mmap(start: usize, len: usize, prot: usize) -> isize {
    trace!("kernel: sys_mmap");
    mmap_current(start, len, prot)
}

/// Unmap memory.
pub fn sys_munmap(start: usize, len: usize) -> isize {
    trace!("kernel: sys_munmap");
    munmap_current(start, len)
}

/// change data segment size
pub fn sys_sbrk(size: i32) -> isize {
    trace!("kernel: sys_sbrk");
    if let Some(old_brk) = change_program_brk(size) {
        old_brk as isize
    } else {
        -1
    }
}
