extern crate libspacetime;

use libspacetime::mars::MarsTime;

#[test]
pub fn test_marstime() {
    // TODO: have a way to make sure it returned something real
    let _time = MarsTime::now();
}
