use std::{io, os::windows::io::AsRawHandle, time::Duration};

use ratatui::crossterm::event;
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{
        Console::{ENHANCED_KEY, INPUT_RECORD, KEY_EVENT, PeekConsoleInputW, ReadConsoleInputW},
        Threading::WaitForSingleObject,
    },
    UI::Input::KeyboardAndMouse::{
        SCANCODE_LSHIFT, SCANCODE_RSHIFT, VIRTUAL_KEY, VK_CONTROL, VK_MENU, VK_SHIFT,
    },
};

use super::Input;
#[cfg(test)]
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{VK_A, VK_ESCAPE};

fn modifier(vk: VIRTUAL_KEY, scan: u16, flags: u32) -> Option<&'static str> {
    let enhanced = flags & ENHANCED_KEY != 0;
    Some(match vk {
        VK_SHIFT => match u32::from(scan) {
            SCANCODE_LSHIFT => "Left Shift",
            SCANCODE_RSHIFT => "Right Shift",
            _ => "Shift",
        },
        VK_CONTROL if enhanced => "Right Ctrl",
        VK_CONTROL => "Left Ctrl",
        VK_MENU if enhanced => "Right Alt",
        VK_MENU => "Left Alt",
        _ => return None,
    })
}

pub fn next() -> io::Result<Option<Input>> {
    let stdin = io::stdin();
    let handle = stdin.as_raw_handle();
    // This loop is the sole console reader. Peek before choosing who consumes
    // the front record, so ordinary events retain Crossterm's real decoding.
    let mut record: INPUT_RECORD = unsafe { std::mem::zeroed() };
    let mut count = 0;
    unsafe {
        match WaitForSingleObject(handle, 50) {
            WAIT_TIMEOUT => return Ok(None),
            WAIT_OBJECT_0 => {}
            _ => return Err(io::Error::last_os_error()),
        }
        if PeekConsoleInputW(handle, &mut record, 1, &mut count) == 0 {
            return Err(io::Error::last_os_error());
        }
        if count == 0 {
            return Ok(None);
        }
        if record.EventType == KEY_EVENT as u16 {
            let key = record.Event.KeyEvent;
            if let Some(name) = modifier(
                key.wVirtualKeyCode,
                key.wVirtualScanCode,
                key.dwControlKeyState,
            ) {
                if ReadConsoleInputW(handle, &mut record, 1, &mut count) == 0 {
                    return Err(io::Error::last_os_error());
                }
                let kind = if key.bKeyDown != 0 {
                    "Press"
                } else {
                    "Release"
                };
                return Ok(Some(Input::Raw(format!(
                    "{name} {kind}  vk=0x{:02X} scan=0x{:02X} repeat={} flags=0x{:04X}",
                    key.wVirtualKeyCode,
                    key.wVirtualScanCode,
                    key.wRepeatCount,
                    key.dwControlKeyState
                ))));
            }
        }
    }
    // Crossterm 0.28 checks the timeout after each ignored record. A
    // positive timeout could let it swallow a following modifier.
    if event::poll(Duration::ZERO)? {
        return event::read().map(Input::Normal).map(Some);
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows_sys::Win32::System::Console::LEFT_CTRL_PRESSED;

    #[test]
    fn only_intercept_the_three_virtual_keys_crossterm_discards() {
        assert_eq!(
            modifier(VK_SHIFT, SCANCODE_LSHIFT as u16, 0),
            Some("Left Shift")
        );
        assert_eq!(
            modifier(VK_SHIFT, SCANCODE_RSHIFT as u16, 0),
            Some("Right Shift")
        );
        for (vk, left, right) in [
            (VK_CONTROL, "Left Ctrl", "Right Ctrl"),
            (VK_MENU, "Left Alt", "Right Alt"),
        ] {
            assert_eq!(modifier(vk, 0, 0), Some(left));
            assert_eq!(modifier(vk, 0, ENHANCED_KEY), Some(right));
        }
        assert_eq!(modifier(VK_A, 0, LEFT_CTRL_PRESSED), None); // Ctrl+A
        assert_eq!(modifier(VK_ESCAPE, 0, 0), None);
    }
}

#[cfg(test)]
#[test]
fn console_sequence() {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::SCANCODE_CTRL;
    const US_QWERTY_SCANCODE_A: u16 = 0x1e;

    use event::{Event, KeyModifiers};
    use windows_sys::Win32::System::Console::*;
    // Never inject test records into the caller's console.
    if std::env::var_os("RATATUI_DEBUG_TEST_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "windows::console_sequence"])
            .env("RATATUI_DEBUG_TEST_CHILD", "1")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    unsafe {
        FreeConsole();
        assert_ne!(AllocConsole(), 0);
        let console = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open("CONIN$")
            .unwrap();
        let handle = console.as_raw_handle();
        assert_ne!(SetStdHandle(STD_INPUT_HANDLE, handle), 0);
        std::mem::forget(console);
        let mut records: [INPUT_RECORD; 4] = std::mem::zeroed();
        for (i, record) in records.iter_mut().enumerate() {
            let ctrl = i == 0 || i == 3;
            record.EventType = KEY_EVENT as u16;
            record.Event.KeyEvent = KEY_EVENT_RECORD {
                bKeyDown: (i < 2) as i32,
                wRepeatCount: 1,
                wVirtualKeyCode: if ctrl { VK_CONTROL } else { VK_A },
                wVirtualScanCode: if ctrl {
                    SCANCODE_CTRL as u16
                } else {
                    US_QWERTY_SCANCODE_A
                },
                uChar: KEY_EVENT_RECORD_0 {
                    UnicodeChar: if ctrl { 0 } else { 1 },
                },
                dwControlKeyState: if i == 3 { 0 } else { LEFT_CTRL_PRESSED },
            };
        }
        let mut written = 0;
        assert_ne!(
            WriteConsoleInputW(handle, records.as_ptr(), 4, &mut written),
            0
        );
        assert_eq!(written, 4);
    }
    let mut events = Vec::new();
    for _ in 0..12 {
        match next().unwrap() {
            Some(Input::Raw(s)) => events.push(s.split("  ").next().unwrap().to_owned()),
            Some(Input::Normal(Event::Key(k))) => {
                assert!(k.modifiers.contains(KeyModifiers::CONTROL));
                events.push(format!("{:?}", k.kind));
            }
            _ => {}
        }
        if events.len() == 4 {
            break;
        }
    }
    assert_eq!(
        events,
        ["Left Ctrl Press", "Press", "Release", "Left Ctrl Release"]
    );
}
