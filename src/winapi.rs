use serde::Serialize;
use std::collections::HashMap;
use std::io::{Error, ErrorKind};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Graphics::Gdi::{
    ChangeDisplaySettingsExW, EnumDisplayDevicesW, EnumDisplaySettingsExW, CDS_UPDATEREGISTRY,
    DEVMODEW, DISPLAY_DEVICEW, DISPLAY_DEVICE_ATTACHED_TO_DESKTOP, DISP_CHANGE_SUCCESSFUL, DM_PELSHEIGHT,
    DM_PELSWIDTH, EDS_RAWMODE, ENUM_CURRENT_SETTINGS,
};

pub struct ARC;

#[derive(Serialize)]
pub struct Resolution {
    pub width: u16,
    pub height: u16,
}

impl ARC {
    /// Resolves the wide device name for a display id.
    /// - `None` -> `Ok(None)`, meaning the primary display (a null device
    ///   pointer should be used at the call site).
    /// - `Some(index)` -> `Ok(Some(name))`, the null-terminated device name
    ///   buffer for that adapter, or `Err` if no such adapter exists.
    fn device_name(id: Option<u8>) -> Result<Option<[u16; 32]>, Error> {
        match id {
            None => Ok(None),
            Some(index) => {
                let mut device: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
                device.cb = size_of::<DISPLAY_DEVICEW>() as u32;
                let found = unsafe { EnumDisplayDevicesW(null(), index as u32, &mut device, 0) };
                if found == 0 {
                    return Err(Error::new(
                        ErrorKind::NotFound,
                        format!("No display found with id {index}"),
                    ));
                }
                Ok(Some(device.DeviceName))
            }
        }
    }

    /// This will set the resolution of the selected display
    /// # Params
    /// `id`:
    /// - `None` - The default primary display is selected.
    /// - `Some(u8)` - The specified display is updated
    pub fn set_resolution(id: Option<u8>, width: u16, height: u16) -> Result<(), Error> {
        let device_name = Self::device_name(id)?;
        let device_ptr: *const u16 = match &device_name {
            None => null(),
            Some(name) => name.as_ptr(),
        };

        let mut dev_mode: DEVMODEW = unsafe { std::mem::zeroed() };
        dev_mode.dmSize = size_of::<DEVMODEW>() as u16;
        let read = unsafe {
            EnumDisplaySettingsExW(
                device_ptr,
                ENUM_CURRENT_SETTINGS,
                &mut dev_mode,
                EDS_RAWMODE,
            )
        };
        if read == 0 {
            return Err(Error::other(
                "EnumDisplaySettingsExW failed to read current display settings",
            ));
        }

        dev_mode.dmPelsWidth = width as u32;
        dev_mode.dmPelsHeight = height as u32;
        dev_mode.dmFields |= DM_PELSWIDTH | DM_PELSHEIGHT;

        let result = unsafe {
            ChangeDisplaySettingsExW(
                device_ptr,
                &dev_mode,
                null_mut(),
                CDS_UPDATEREGISTRY,
                null(),
            )
        };
        if result != DISP_CHANGE_SUCCESSFUL {
            return Err(Error::other(format!(
                "ChangeDisplaySettingsExW failed to set {width}x{height} (DISP_CHANGE code {result})"
            )));
        }

        Ok(())
    }

    /// This will return the resolution of the selected display
    /// # Params
    /// `id`:
    ///  - `None` - The default primary display is selected.
    ///  - `Some(u8)` - The specified display's resolution is returned.
    pub fn get_display_setting(id: Option<u8>) -> Result<Resolution, Error> {
        let device_name = Self::device_name(id)?;
        let device_ptr: *const u16 = match &device_name {
            None => null(),
            Some(name) => name.as_ptr(),
        };

        let mut dev_mode: DEVMODEW = unsafe { std::mem::zeroed() };
        dev_mode.dmSize = size_of::<DEVMODEW>() as u16;

        let ok = unsafe {
            EnumDisplaySettingsExW(
                device_ptr,
                ENUM_CURRENT_SETTINGS,
                &mut dev_mode,
                EDS_RAWMODE,
            )
        };
        if ok == 0 {
            return Err(Error::other(
                "EnumDisplaySettingsExW failed to retrieve display settings",
            ));
        }

        Ok(Resolution {
            width: dev_mode.dmPelsWidth as u16,
            height: dev_mode.dmPelsHeight as u16,
        })
    }

    /// This will return the resolution of all connected display's and their id's
    pub fn get_display_settings() -> Result<HashMap<u8, Resolution>, Error> {
        let mut displays = HashMap::new();
        let mut index: u32 = 0;

        loop {
            let mut device: DISPLAY_DEVICEW = unsafe { std::mem::zeroed() };
            device.cb = size_of::<DISPLAY_DEVICEW>() as u32;
            let found = unsafe { EnumDisplayDevicesW(null(), index, &mut device, 0) };
            if found == 0 {
                break;
            }

            if device.StateFlags & DISPLAY_DEVICE_ATTACHED_TO_DESKTOP != 0 {
                let mut dev_mode: DEVMODEW = unsafe { std::mem::zeroed() };
                dev_mode.dmSize = size_of::<DEVMODEW>() as u16;

                let ok = unsafe {
                    EnumDisplaySettingsExW(
                        device.DeviceName.as_ptr(),
                        ENUM_CURRENT_SETTINGS,
                        &mut dev_mode,
                        EDS_RAWMODE,
                    )
                };
                if ok != 0 {
                    displays.insert(
                        index as u8,
                        Resolution {
                            width: dev_mode.dmPelsWidth as u16,
                            height: dev_mode.dmPelsHeight as u16,
                        },
                    );
                }
            }

            index += 1;
        }

        Ok(displays)
    }
}
