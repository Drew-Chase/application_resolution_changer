use std::ptr::null_mut;
use windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE;
use windows_sys::Win32::System::Console::{
    GetStdHandle, STD_ERROR_HANDLE, STD_HANDLE, STD_OUTPUT_HANDLE,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    MB_ICONERROR, MB_ICONINFORMATION, MB_OK, MB_SETFOREGROUND, MESSAGEBOX_STYLE, MessageBoxW,
};

const TITLE: &str = "Application Resolution Changer";

/// Encodes a string as a null-terminated UTF-16 buffer for the `*W` win32 apis.
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Whether the given standard stream is something we can actually write to.
///
/// A release build is a `windows` subsystem binary, so it gets no console of its
/// own and its standard handles are null when launched from explorer or a
/// shortcut - that is the case a message box exists for. Anything that hands the
/// process a usable handle (a terminal, a pseudoconsole, or a redirect to a file
/// or pipe) is better served by plain text, so writing beats a modal dialog.
///
/// Deliberately not `GetConsoleWindow`: that returns null under a pseudoconsole
/// and under redirection, which would pop a blocking dialog in a working shell.
fn has_stream(stream: STD_HANDLE) -> bool {
    let handle = unsafe { GetStdHandle(stream) };
    !handle.is_null() && handle != INVALID_HANDLE_VALUE
}

fn message_box(text: &str, icon: MESSAGEBOX_STYLE) {
    let text = wide(text);
    let title = wide(TITLE);
    unsafe {
        MessageBoxW(
            null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | icon | MB_SETFOREGROUND,
        )
    };
}

/// Reports normal output: display listings, help, version.
pub fn info(text: &str) {
    if has_stream(STD_OUTPUT_HANDLE) {
        println!("{text}");
    } else {
        message_box(text, MB_ICONINFORMATION);
    }
}

/// Reports a failure: win32 errors, bad arguments, a command that would not start.
pub fn error(text: &str) {
    if has_stream(STD_ERROR_HANDLE) {
        eprintln!("{text}");
    } else {
        message_box(text, MB_ICONERROR);
    }
}
