//! Is Orbyte's window out of sight? It only sleeps when the answer is a sure yes: sleeping while
//! someone can still see the window means their clicks go nowhere.

/// Can this program's window hide ours? Alt+Tab, the taskbar, the Start menu and the desktop are all
/// full-screen windows for a moment, but you can see past them or they're gone again at once.
pub fn hides(exe: &str, class: &str) -> bool {
    const PASSING: [&str; 7] = ["explorer.exe", "searchhost.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "textinputhost.exe", "lockapp.exe", "orbyte.exe"];
    !exe.is_empty() && (class == "CabinetWClass" || !PASSING.iter().any(|p| exe.eq_ignore_ascii_case(p)))
}

/// Is `me` completely behind `front`? Left, top, right, bottom, on the desktop that spans every screen,
/// so a screen left of the main one has numbers below zero.
pub fn inside(me: [i32; 4], front: [i32; 4]) -> bool {
    const EDGE: i32 = 2;
    me[2] > me[0] && me[3] > me[1] && front[0] <= me[0] + EDGE && front[1] <= me[1] + EDGE && front[2] >= me[2] - EDGE && front[3] >= me[3] - EDGE
}

/// How much of a picture can be copied: what it says it is, but never more than its buffer holds.
pub fn part(says: (i32, i32), real: (u32, u32)) -> (u32, u32) {
    ((says.0.max(1) as u32).min(real.0), (says.1.max(1) as u32).min(real.1))
}

/// The crash notes of the last run in a log, shortened to fit a report.
pub fn crash_lines(log: &str) -> String {
    let run = log.rfind(" started\n").map_or(log, |i| &log[i..]);
    let l: Vec<&str> = run.lines().filter(|l| l.contains("CRASH ")).take(4).collect();
    l.join("\n").chars().take(1800).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_that_just_grew_is_copied_only_as_far_as_its_buffer() {
        assert_eq!(part((2560, 1440), (1280, 720)), (1280, 720)); // a game going full screen
        assert_eq!(part((800, 600), (2560, 1440)), (800, 600)); // and leaving it
        assert_eq!(part((0, 0), (1280, 720)), (1, 1)); // minimized
    }

    #[test]
    fn only_the_last_run_is_reported() {
        let log = "10:00:00 Orbyte 0.17.0 started\n10:01:00 CRASH old\n11:00:00 Orbyte 0.17.1 started\n11:01:00 fine\nCRASH c0000005 in x.dll+1\n";
        assert_eq!(crash_lines(log), "CRASH c0000005 in x.dll+1");
        assert_eq!(crash_lines("11:00:00 Orbyte 0.17.1 started\n"), "");
    }

    const MAIN: [i32; 4] = [0, 0, 2560, 1440];

    #[test]
    fn a_game_on_the_same_screen_covers_us() {
        assert!(inside([100, 100, 1500, 1000], MAIN));
        assert!(inside([0, 0, 2560, 1392], MAIN)); // maximized above the taskbar
    }

    #[test]
    fn a_game_on_another_screen_does_not() {
        assert!(!inside([-1920, 0, 0, 1040], MAIN)); // screen on the left
        assert!(!inside([2560, 0, 4480, 1040], MAIN)); // on the right
        assert!(!inside([0, -1080, 1920, -40], MAIN)); // above
        assert!(!inside([-300, 100, 1200, 900], MAIN)); // across two
    }

    #[test]
    fn a_strip_still_showing_counts_as_visible() {
        assert!(!inside([0, 0, 2560, 1440], [0, 0, 2500, 1440]));
        assert!(!inside([0, 0, 0, 0], MAIN));
    }

    #[test]
    fn windows_own_screens_never_hide_us() {
        assert!(!hides("explorer.exe", "XamlExplorerHostIslandWindow")); // Alt+Tab
        assert!(!hides("Explorer.EXE", "Shell_TrayWnd"));
        assert!(!hides("SearchHost.exe", "Windows.UI.Core.CoreWindow"));
        assert!(!hides("", "Unknown"));
        assert!(hides("explorer.exe", "CabinetWClass")); // a folder window
        assert!(hides("cs2.exe", "SDL_app"));
    }
}
