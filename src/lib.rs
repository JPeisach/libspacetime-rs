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

    #[test]
    fn unix_epoch() {
        unsafe {
            let mut mt = mars_tm {
                mars_tm_sec: 57,
                mars_tm_min: 5,
                mars_tm_hour: 7,
                mars_tm_msol: 26,
                mars_tm_mon: 19,
                mars_tm_year: 191,

                // undefined
                mars_tm_wsol: 0,
                mars_tm_ysol: 0,
                mars_tm_amtoff: 0,
                mars_tm_zone: std::ptr::null(),
            };

            let converted: mars_time_t = mkmarstime(&mut mt);
            let epoch = mars_time_to_earth_time(converted);

            if epoch != 0 {
                panic!("Epoch is not 0: {}", epoch);
            }
        }
    }
}
