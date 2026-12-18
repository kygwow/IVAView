//! Read the original TIFF directory, before indexing advances to another page.
use super::Tif;
use tiff::tags::Tag;
type Spacing = [Option<f32>; 3];

fn unit(s: &str) -> Option<f32> {
    Some(match s.trim().to_lowercase().as_str() {
        "µm" | "μm" | "um" | "micron" | "microns" | "micrometer" | "micrometre" => 1.,
        "nm" => 0.001,
        "pm" => 0.000001,
        "mm" => 1000.,
        "cm" => 10000.,
        "m" => 1e6,
        "inch" | "in" => 25400.,
        "å" => 0.0001,
        _ => return None,
    })
}
fn valid(x: f32) -> Option<f32> {
    (x.is_finite() && x > 0.).then_some(x)
}
fn metadata(desc: &str, res: [Option<f32>; 2], tiff_unit: Option<f32>) -> Spacing {
    if desc.contains("OME") {
        if let Some(doc) = roxmltree::Document::parse(desc).ok() {
            if let Some(p) = doc.descendants().find(|n| n.has_tag_name("Pixels")) {
                return ["PhysicalSizeX", "PhysicalSizeY", "PhysicalSizeZ"].map(|key| {
                    let scale = unit(p.attribute(format!("{key}Unit").as_str()).unwrap_or("um"))?;
                    valid(p.attribute(key)?.parse::<f32>().ok()? * scale)
                });
            }
        }
    }
    let field = |key: &str| {
        desc.lines()
            .filter_map(|line| line.split_once('='))
            .find(|(k, _)| *k == key)
            .map(|(_, v)| v.trim())
    };
    let ij = desc.starts_with("ImageJ=");
    let ij_unit = field("unit").and_then(unit);
    let xy = tiff_unit.or(if ij { ij_unit } else { None });
    let [x, y] = res.map(|r| valid(xy? / r?));
    let z = if ij {
        field("spacing").and_then(|s| valid(s.parse::<f32>().ok()? * ij_unit?))
    } else {
        None
    };
    [x, y, z]
}
pub fn read(d: &mut Tif, desc: &str) -> Spacing {
    let scale = match d.get_tag_unsigned::<u16>(Tag::ResolutionUnit).ok() {
        Some(2) => Some(25400.),
        Some(3) => Some(10000.),
        _ => None,
    };
    let res = [Tag::XResolution, Tag::YResolution].map(|tag| {
        let r = d.get_tag(tag).ok()?.into_u32_vec().ok()?;
        valid(*r.first()? as f32 / *r.get(1)? as f32)
    });
    metadata(desc, res, scale)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ome_units_and_missing_axes() {
        let xml = r#"<OME><Image><Pixels PhysicalSizeX="250" PhysicalSizeXUnit="nm" PhysicalSizeY="0.5" PhysicalSizeZ="0.01" PhysicalSizeZUnit="mm"/></Image></OME>"#;
        assert_eq!(
            metadata(xml, [None; 2], None),
            [Some(0.25), Some(0.5), Some(10.)]
        );
        assert_eq!(
            metadata(
                r#"<OME><Pixels PhysicalSizeX="NaN" PhysicalSizeZ="-2"/></OME>"#,
                [Some(1.); 2],
                Some(25400.)
            ),
            [None; 3]
        );
    }
    #[test]
    fn imagej_resolution() {
        assert_eq!(
            metadata(
                "ImageJ=1.54\nunit=micron\nspacing=3",
                [Some(4.), Some(2.)],
                None
            ),
            [Some(0.25), Some(0.5), Some(3.)]
        );
        assert_eq!(metadata("", [Some(4.), Some(2.)], None), [None; 3]);
    }
}
