use super::{science::Channel, Arc, Frame, Pixels, Result, Stack};

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plane {
    #[default]
    XY,
    YX,
    XZ,
    ZX,
    YZ,
    ZY,
}
impl Plane {
    pub const ALL: [Self; 6] = [Self::XY, Self::YX, Self::XZ, Self::ZX, Self::YZ, Self::ZY];
    // Source axes for horizontal, vertical and slice coordinates.
    pub fn axes(self) -> [usize; 3] {
        match self {
            Self::XY => [0, 1, 2],
            Self::YX => [1, 0, 2],
            Self::XZ => [0, 2, 1],
            Self::ZX => [2, 0, 1],
            Self::YZ => [1, 2, 0],
            Self::ZY => [2, 1, 0],
        }
    }
}
impl Stack {
    pub fn section(
        &mut self,
        plane: Plane,
        page: usize,
        mix: Option<&[Channel]>,
        cancelled: impl Fn() -> bool,
    ) -> Result<Arc<Frame>> {
        let read = |s: &mut Self, i| match mix {
            Some(channels) => s.composite(i * channels.len(), channels),
            None => s.get(i),
        };
        if plane == Plane::XY {
            return read(self, page);
        }
        let z = self.layout.as_ref().map_or(self.count, |l| l.z);
        let c = self
            .layout
            .as_ref()
            .filter(|_| mix.is_none())
            .map_or(1, |l| l.c);
        let base = self.get(0)?;
        let dims = [base.w as usize, base.h as usize, z];
        let [x, y, s] = plane.axes();
        let (w, h) = (dims[x], dims[y]);
        let slice = page / c % dims[s];
        let start = page / c / dims[s] * z * c + page % c;
        let n = w
            .checked_mul(h)
            .filter(|&n| n <= 64 * 1024 * 1024)
            .ok_or("Section exceeds 64 megapixels")?;
        let mut out = None;
        let mut label = None;
        let layers = if s == 2 { slice..slice + 1 } else { 0..z };
        for k in layers {
            if cancelled() {
                return Err("Section cancelled".into());
            }
            let f = read(self, start + k * c)?;
            if f.w != base.w || f.h != base.h || *label.get_or_insert(f.label()) != f.label() {
                return Err("Permute requires uniform stack dimensions and pixel types".into());
            }
            // Scatter only the requested line from each source plane. No volume copy.
            macro_rules! copy {
                ($kind:ident,$src:ident,$channels:expr)=>{{
                    let Pixels::$kind(dst)=out.get_or_insert_with(||Pixels::$kind(vec![Default::default();n*$channels])) else {return Err("Inconsistent pixels".into())};
                    let mut pos=[0,0,k];
                    pos[s]=slice;
                    for j in (if s==1 {slice..slice+1}else{0..dims[1]}) {
                        pos[1]=j;
                        for i in (if s==0 {slice..slice+1}else{0..dims[0]}) {
                            pos[0]=i;
                            let a=(j*dims[0]+i)*$channels;
                            let b=(pos[y]*w+pos[x])*$channels;
                            dst[b..b+$channels].copy_from_slice(&$src[a..a+$channels]);
                        }
                    }
                }}
            }
            match &f.data {
                Pixels::Gray(v) => copy!(Gray, v, 1),
                Pixels::Word(v) => copy!(Word, v, 1),
                Pixels::Float(v) => copy!(Float, v, 1),
                Pixels::Linear(v) => copy!(Linear, v, 4),
                Pixels::Color(v) => copy!(Color, v, 4),
                Pixels::Wide(v) => copy!(Wide, v, 4),
            }
        }
        let mut result = Frame::new(w as u32, h as u32, out.ok_or("Empty stack")?)?;
        result.packed_rgb = base.packed_rgb && mix.is_none();
        result.tags = base.tags.clone();
        result.tags.push(("Section", format!("{plane:?}")));
        Ok(Arc::new(result))
    }
}
