// Which processes are using a microphone, from Windows' own list of audio
// sessions. A quiet call has no sound to notice, but it keeps the microphone.

use std::collections::HashSet;

use windows::{
    core::Interface,
    Win32::{
        Media::Audio::{
            eCapture, AudioSessionStateActive, IAudioSessionControl2, IAudioSessionManager2,
            IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE,
        },
        System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED},
    },
};

/// Call it on a background thread: asking Windows can take a moment.
pub fn recording() -> windows::core::Result<HashSet<u32>> {
    let mut processes = HashSet::new();
    unsafe {
        // Already initialised on this thread is fine too.
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let devices: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let microphones = devices.EnumAudioEndpoints(eCapture, DEVICE_STATE_ACTIVE)?;
        for index in 0..microphones.GetCount()? {
            let manager: IAudioSessionManager2 =
                microphones.Item(index)?.Activate(CLSCTX_ALL, None)?;
            let sessions = manager.GetSessionEnumerator()?;
            for index in 0..sessions.GetCount()? {
                let session = sessions.GetSession(index)?;
                if session.GetState()? == AudioSessionStateActive {
                    processes.insert(session.cast::<IAudioSessionControl2>()?.GetProcessId()?);
                }
            }
        }
    }
    Ok(processes)
}
