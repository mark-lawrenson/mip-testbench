use highs_sys::*;
use std::ffi::{CStr, CString};

fn main() {
    let path = CString::new(std::env::args().nth(1).unwrap()).unwrap();
    let threads = std::env::var("MT_INTEGRATION_THREADS").unwrap().parse().unwrap();
    unsafe {
        let h = Highs_create();
        assert!(!h.is_null());
        assert_eq!(Highs_setIntOptionValue(h, c"threads".as_ptr(), threads), 0);
        assert_eq!(Highs_readModel(h, path.as_ptr()), 0);
        assert_eq!(Highs_run(h), 0);
        assert_eq!(Highs_getModelStatus(h), MODEL_STATUS_OPTIMAL);
        assert!((Highs_getObjectiveValue(h) - 65.).abs() <= 1e-6);
        Highs_destroy(h);
        println!("optimum 65 revision={}", CStr::from_ptr(Highs_githash()).to_str().unwrap());
    }
}
