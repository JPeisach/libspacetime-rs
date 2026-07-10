use std::fmt;

extern crate libspacetime_sys as ffi;

// TODO: Is this how I want to define the structure?
// These fields tend to be private... I don't think we need to
// have platform abstraction.
//
#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub struct MarsTime(ffi::mars_time_t);

impl MarsTime {
    pub const UNIX_EPOCH: MarsTime = MarsTime(2948598360);

    pub fn now() -> MarsTime {
        let mars_time = unsafe { ffi::mars_time(std::ptr::null_mut()) };
        MarsTime(mars_time)
    }
}

impl fmt::Debug for MarsTime {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MarsTime").field("", &self.0).finish()
    }
}
