//! H.264 helpers: split encoder output (Annex B) into NAL units and build the headers that
//! RTMP and MP4 need.

/// NAL units in an Annex B buffer, without start codes.
pub fn nals(d: &[u8]) -> Vec<&[u8]> {
    let mut starts = Vec::new(); // (start code position, first payload byte)
    let mut i = 0;
    while i + 3 <= d.len() {
        if d[i + 2] > 1 {
            i += 3; // no start code can hold this byte, so none begins before it
        } else if d[i] == 0 && d[i + 1] == 0 && d[i + 2] == 1 {
            let from = if i > 0 && d[i - 1] == 0 { i - 1 } else { i };
            starts.push((from, i + 3));
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut out = Vec::with_capacity(starts.len());
    for (n, &(_, s)) in starts.iter().enumerate() {
        let end = starts.get(n + 1).map_or(d.len(), |x| x.0);
        let mut nal = &d[s..end];
        while let Some((&0, rest)) = nal.split_last() {
            nal = rest; // trailing zero bytes are padding
        }
        if !nal.is_empty() {
            out.push(nal);
        }
    }
    out
}

/// One encoded frame, ready to mux.
#[derive(Clone, Debug, Default)]
pub struct Frame {
    /// Length-prefixed NAL units (no parameter sets or delimiters).
    pub avcc: Vec<u8>,
    pub key: bool,
    pub sps: Option<Vec<u8>>,
    pub pps: Option<Vec<u8>>,
}

/// With B-frames, pictures come out of the encoder in a different order than they're shown. This
/// gives each one a steady time to be sent (`dts`) and how much later it's shown (`cts`).
#[derive(Default)]
pub struct Order {
    waiting: std::collections::VecDeque<u64>,
    /// How far ahead sending runs, in microseconds. Zero without B-frames.
    pub lead: u64,
    last: Option<u64>,
}
impl Order {
    pub fn new(lead: u64) -> Order {
        Order { lead, ..Default::default() }
    }
    pub fn put(&mut self, pts: u64) {
        if self.lead > 0 {
            self.waiting.push_back(pts);
        }
    }
    pub fn take(&mut self, pts: u64, key: bool) -> (u64, u32) {
        if self.lead == 0 {
            return (pts, 0);
        }
        if key {
            // Everything before a keyframe has been sent, or was dropped by the encoder.
            while self.waiting.front().is_some_and(|p| *p < pts) {
                self.waiting.pop_front();
            }
        }
        let mut dts = self.waiting.pop_front().unwrap_or(pts).saturating_sub(self.lead);
        if let Some(l) = self.last {
            dts = dts.max(l + 1);
        }
        dts = dts.min(pts);
        self.last = Some(dts);
        (dts, (pts - dts) as u32)
    }
}

pub fn parse_frame(d: &[u8]) -> Frame {
    let mut f = Frame { avcc: Vec::with_capacity(d.len() + 16), ..Default::default() };
    for n in nals(d) {
        match n[0] & 0x1f {
            7 => f.sps = Some(n.to_vec()),
            8 => f.pps = Some(n.to_vec()),
            9 | 12 => {}
            t => {
                f.key |= t == 5;
                f.avcc.extend_from_slice(&(n.len() as u32).to_be_bytes());
                f.avcc.extend_from_slice(n);
            }
        }
    }
    f
}

/// AVCDecoderConfigurationRecord.
pub fn avc_config(sps: &[u8], pps: &[u8]) -> Vec<u8> {
    let b = |i: usize| sps.get(i).copied().unwrap_or(0);
    let mut v = vec![1, b(1), b(2), b(3), 0xff, 0xe1];
    v.extend_from_slice(&(sps.len() as u16).to_be_bytes());
    v.extend_from_slice(sps);
    v.push(1);
    v.extend_from_slice(&(pps.len() as u16).to_be_bytes());
    v.extend_from_slice(pps);
    if matches!(b(1), 100 | 110 | 122 | 144) {
        v.extend_from_slice(&[0xfd, 0xf8, 0xf8, 0]); // 4:2:0, 8-bit
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_every_start_code() {
        // Every mix of the bytes that matter, checked against looking at each place in turn.
        let mut seed = 7u32;
        for len in 0..400usize {
            let d: Vec<u8> = (0..len).map(|_| { seed = seed.wrapping_mul(1664525).wrapping_add(1013904223); [0, 0, 0, 1, 1, 2, 9][(seed >> 24) as usize % 7] }).collect();
            let (mut at, mut i) = (vec![], 0);
            while i + 3 <= d.len() {
                if d[i..i + 3] == [0, 0, 1] { at.push((if i > 0 && d[i - 1] == 0 { i - 1 } else { i }, i + 3)); i += 3 } else { i += 1 }
            }
            let want: Vec<&[u8]> = at.iter().enumerate().map(|(n, a)| { let e = at.get(n + 1).map_or(d.len(), |x| x.0).max(a.1); let x = &d[a.1..e]; &x[..x.iter().rposition(|b| *b != 0).map_or(0, |p| p + 1)] }).filter(|x| !x.is_empty()).collect();
            assert_eq!(nals(&d), want);
        }
    }
    #[test]
    fn splits_mixed_start_codes_and_padding() {
        let d = [0, 0, 0, 1, 0x67, 1, 2, 0, 0, 1, 0x68, 3, 0, 0, 0, 1, 0x65, 9, 0, 0, 0, 0, 1, 0x41, 7];
        let n: Vec<_> = nals(&d).iter().map(|n| n.to_vec()).collect();
        assert_eq!(n, vec![vec![0x67, 1, 2], vec![0x68, 3], vec![0x65, 9], vec![0x41, 7]]);
        let f = parse_frame(&d);
        assert!(f.key);
        assert_eq!(f.sps, Some(vec![0x67, 1, 2]));
        assert_eq!(f.avcc, [0, 0, 0, 2, 0x65, 9, 0, 0, 0, 2, 0x41, 7]);
        assert!(nals(&[]).is_empty() && nals(&[0, 0, 1]).is_empty());
    }
}
