use objc2_foundation::{NSString, ns_string};

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOPMAssertionCreateWithName(
        kind: &NSString,
        level: u32,
        name: &NSString,
        id: &mut u32,
    ) -> i32;
    fn IOPMAssertionRelease(id: u32) -> i32;
}

const LEVEL_ON: u32 = 255;

pub struct Awake(u32);

impl Awake {
    pub fn hold() -> Option<Self> {
        let mut id = 0;
        let ret = unsafe {
            IOPMAssertionCreateWithName(
                ns_string!("PreventUserIdleDisplaySleep"),
                LEVEL_ON,
                ns_string!("Vigil"),
                &mut id,
            )
        };
        (ret == 0).then_some(Self(id))
    }
}

impl Drop for Awake {
    fn drop(&mut self) {
        unsafe { IOPMAssertionRelease(self.0) };
    }
}

#[cfg(test)]
mod tests {
    use super::Awake;
    use std::process::Command;

    fn listed() -> bool {
        let out = Command::new("pmset")
            .args(["-g", "assertions"])
            .output()
            .unwrap();
        let me = format!("pid {}(", std::process::id());
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .any(|l| l.contains(&me) && l.contains("\"Vigil\""))
    }

    #[test]
    fn hold_and_release() {
        let awake = Awake::hold().expect("IOKit recusou a assertion");
        assert!(listed(), "pmset não mostra a assertion");
        drop(awake);
        assert!(!listed(), "assertion continuou depois do drop");
    }
}
