use crate::Config;
#[derive(Clone, Copy)]
pub enum Cue {
    Press,
    Deny,
    Landed,
    Glint,
    BubbleTap,
    Whisk,
    Off,
    Clack,
    Crinkle,
    Glide,
    Paid,
}

impl Config {
    pub fn sound(&self, cue: Cue, gain: f32) {
        if self.mute || self.volume == 0 {
            return;
        }
        let data: &[u8] = match cue {
            Cue::Press => include_bytes!("../assets/Press.pcm"),
            Cue::Deny => include_bytes!("../assets/Deny.pcm"),
            Cue::Landed => include_bytes!("../assets/Landed.pcm"),
            Cue::Glint => include_bytes!("../assets/Glint.pcm"),
            Cue::BubbleTap => include_bytes!("../assets/BubbleTap.pcm"),
            Cue::Whisk => include_bytes!("../assets/Whisk.pcm"),
            Cue::Off => include_bytes!("../assets/Off.pcm"),
            Cue::Clack => include_bytes!("../assets/Clack.pcm"),
            Cue::Crinkle => include_bytes!("../assets/Crinkle.pcm"),
            Cue::Glide => include_bytes!("../assets/Glide.pcm"),
            Cue::Paid => include_bytes!("../assets/Paid.pcm"),
        };
        let gain = gain * self.volume as f32 / 100.;
        std::thread::spawn(move || {
            use windows_sys::Win32::Media::Audio::*;
            let wave = wave_bytes(data, gain);
            unsafe {
                PlaySoundW(
                    wave.as_ptr() as _,
                    std::ptr::null_mut(),
                    SND_MEMORY | SND_NODEFAULT | SND_SYNC,
                );
            }
        });
    }
}

fn wave_bytes(data: &[u8], gain: f32) -> Vec<u8> {
    let mut wave =
        b"RIFF....WAVEfmt \x10\0\0\0\x01\0\x01\0\x44\xac\0\0\x88\x58\x01\0\x02\0\x10\0data"
            .to_vec();
    wave.reserve(data.len() + 4);
    let length = data.len() as u32;
    wave[4..8].copy_from_slice(&(36 + length).to_le_bytes());
    wave.extend(length.to_le_bytes());
    for sample in data.chunks_exact(2) {
        wave.extend(
            ((i16::from_le_bytes([sample[0], sample[1]]) as f32 * gain) as i16).to_le_bytes(),
        );
    }
    wave
}

#[test]
fn scales_signed_samples_and_sets_wave_size() {
    let wave = wave_bytes(&[0, 128, 0, 64], 0.5);
    assert_eq!(&wave[4..8], &40u32.to_le_bytes());
    assert_eq!(&wave[40..44], &4u32.to_le_bytes());
    assert_eq!(&wave[44..], &[0, 192, 0, 32]);
}
