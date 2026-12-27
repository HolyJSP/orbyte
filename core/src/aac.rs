//! AAC-LC encoding (Fraunhofer FDK AAC), 48 kHz stereo.
use fdk_aac::enc::{AudioObjectType, BitRate, ChannelMode, Encoder, EncoderParams, Transport};

pub const FRAME: usize = 1024;
pub const RATE: u32 = 48000;

pub struct Aac {
    enc: Encoder,
    pcm: Vec<i16>,
    pub asc: Vec<u8>,
    /// Samples the encoder adds before the first real one.
    pub delay: u32,
}

impl Aac {
    pub fn new(kbps: u32) -> Result<Aac, String> {
        let enc = Encoder::new(EncoderParams {
            bit_rate: BitRate::Cbr(kbps * 1000),
            sample_rate: RATE,
            transport: Transport::Raw,
            channels: ChannelMode::Stereo,
            audio_object_type: AudioObjectType::Mpeg4LowComplexity,
        })
        .map_err(|e| format!("AAC encoder: {e:?}"))?;
        let info = enc.info().map_err(|e| format!("AAC encoder: {e:?}"))?;
        let asc = info.confBuf[..info.confSize as usize].to_vec();
        Ok(Aac { delay: info.nDelay, enc, pcm: Vec::new(), asc })
    }

    /// Feed interleaved stereo; returns finished frames of 1024 samples each.
    pub fn push(&mut self, pcm: &[f32]) -> Vec<Vec<u8>> {
        self.pcm.extend(pcm.iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16));
        let mut out = Vec::new();
        let mut buf = [0u8; 2048];
        while self.pcm.len() >= FRAME * 2 {
            let Ok(r) = self.enc.encode(&self.pcm[..FRAME * 2], &mut buf) else {
                self.pcm.clear();
                break;
            };
            self.pcm.drain(..r.input_consumed.max(1));
            if r.output_size > 0 {
                out.push(buf[..r.output_size].to_vec());
            }
        }
        out
    }
}
