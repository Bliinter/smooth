//! Programs that show the screen to others.

/// Is this the program file of OBS or XSplit? Without its folder.
pub fn shows_the_screen(exe: &str) -> bool {
    ["obs64.exe", "obs32.exe", "obs.exe", "xsplit.core.exe"].iter().any(|n| exe.eq_ignore_ascii_case(n))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_for_streaming() {
        for yes in ["obs64.exe", "OBS32.EXE", "XSplit.Core.exe"] {
            assert!(shows_the_screen(yes), "{yes}");
        }
        for no in ["", "obsidian.exe", "obs-browser-page.exe", "XSplitVCam.exe"] {
            assert!(!shows_the_screen(no), "{no}");
        }
    }
}
