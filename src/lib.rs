#![allow(non_upper_case_globals)]
#![allow(non_camel_case_types)]
#![allow(non_snake_case)]

include!(concat!(env!("OUT_DIR"), "/bindings.rs"));

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mars_time_roundtrip() {
        unsafe {
            let time = time(std::ptr::null_mut());
            let mars_time = mars_time(std::ptr::null_mut());
            let earth_time = mars_time_to_earth_time(time);
            let diff = earth_time - mars_time;
            if earth_time - time > 1 {
                panic!("Mars time -> Earth time had a larger difference of {diff}")
            }
        }
    }
}
