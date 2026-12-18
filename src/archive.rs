//! ZIP members are read-only. Never interpret their names as filesystem paths.
use super::*;
use std::{
    fs::File,
    io::{Read, Seek},
    path::Path,
};
use zip::ZipArchive;

const LIMIT: u64 = 512 * 1024 * 1024;

pub fn accepts(p: &Path) -> bool {
    p.extension().is_some_and(|x| x.eq_ignore_ascii_case("zip"))
}
#[derive(Clone)]
pub struct Selection {
    entries: Arc<Vec<(usize, String)>>,
    pub index: usize,
}
impl Selection {
    pub fn name(&self) -> &str {
        &self.entries[self.index].1
    }
    pub fn step(&self, delta: isize) -> Self {
        let n = self.entries.len();
        let index = match delta {
            isize::MIN => 0,
            isize::MAX => n - 1,
            _ => (self.index as isize + delta).rem_euclid(n as isize) as usize,
        };
        Self {
            index,
            ..self.clone()
        }
    }
    fn list<R: Read + Seek>(archive: &mut ZipArchive<R>) -> data::Result<Self> {
        if archive.len() > 100_000 {
            return Err("Too many ZIP entries".into());
        }
        let mut entries = vec![];
        for i in 0..archive.len() {
            let Ok(f) = archive.by_index_raw(i) else {
                continue;
            };
            if !f.is_file() || f.name().starts_with("__MACOSX/") || f.enclosed_name().is_none() {
                continue;
            }
            if Path::new(f.name())
                .extension()
                .is_some_and(|e| data::extensions().any(|x| e.eq_ignore_ascii_case(x)))
            {
                entries.push((i, f.name().to_owned()));
            }
        }
        entries.sort_by(|a, b| browser::natural(&a.1, &b.1));
        if entries.is_empty() {
            return Err("No supported images in ZIP".into());
        }
        Ok(Self {
            entries: Arc::new(entries),
            index: 0,
        })
    }
}
pub fn extract(
    path: &Path,
    selection: Option<Selection>,
    ready: impl FnOnce(Selection),
) -> data::Result<tempfile::NamedTempFile> {
    let mut zip = ZipArchive::new(std::io::BufReader::new(File::open(path)?))?;
    let selected = match selection {
        Some(s) => s,
        None => Selection::list(&mut zip)?,
    };
    ready(selected.clone());
    let f = zip.by_index(selected.entries[selected.index].0)?;
    if f.name() != selected.name() {
        return Err("ZIP changed. Reopen the archive.".into());
    }
    let len = f.size();
    if len > LIMIT {
        return Err("ZIP image exceeds 512 MiB".into());
    }
    let ext = Path::new(selected.name())
        .extension()
        .unwrap()
        .to_string_lossy();
    let mut temp = tempfile::Builder::new()
        .prefix("iva-")
        .suffix(&format!(".{ext}"))
        .tempfile()?;
    if std::io::copy(&mut f.take(len + 1), temp.as_file_mut())? != len {
        return Err("Invalid ZIP image length".into());
    }
    Ok(temp)
}

impl App {
    pub fn archive_bar(&mut self, ctx: &egui::Context) {
        let Some(s) = &self.tools.archive else { return };
        let mut index = s.index;
        let n = s.entries.len();
        egui::Area::new("zip-navigator".into())
            .anchor(egui::Align2::CENTER_TOP, vec2(0., 8.))
            .show(ctx, |ui| {
                ui::card(ctx).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.strong(format!("ZIP   {} / {}", s.index + 1, n));
                        if ui.button("‹").clicked() {
                            index = s.step(-1).index
                        }
                        egui::ComboBox::from_id_salt("images-in-zip")
                            .width((ctx.screen_rect().width() - 190.).clamp(80., 340.))
                            .truncate()
                            .selected_text(s.name())
                            .show_ui(ui, |ui| {
                                let row = ui.spacing().interact_size.y;
                                egui::ScrollArea::vertical().max_height(260.).show_rows(
                                    ui,
                                    row,
                                    n,
                                    |ui, visible| {
                                        for i in visible {
                                            let title = &s.entries[i].1;
                                            if ui
                                                .add_sized(
                                                    [ui.available_width(), row],
                                                    egui::SelectableLabel::new(i == index, title),
                                                )
                                                .on_hover_text(title)
                                                .clicked()
                                            {
                                                index = i;
                                                ui.close_menu();
                                            }
                                        }
                                    },
                                );
                            });
                        if ui.button("›").clicked() {
                            index = s.step(1).index
                        }
                    })
                });
            });
        if index != s.index {
            self.open_member(self.file.clone(), Some(Selection { index, ..s.clone() }));
        }
    }
}

#[test]
fn zip_is_naturally_ordered_and_private() {
    use std::io::Write;
    let mut file = tempfile::NamedTempFile::new().unwrap();
    let mut z = zip::ZipWriter::new(&mut file);
    for name in ["../escape.png", "a/10.jpg", "a/2.png", "other.txt"] {
        z.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        z.write_all(name.as_bytes()).unwrap();
    }
    z.finish().unwrap();
    let mut next = None;
    let temp = extract(file.path(), None, |s| {
        assert_eq!(s.entries.len(), 2);
        next = Some(s.step(1))
    })
    .unwrap();
    assert_eq!(std::fs::read(temp.path()).unwrap(), b"a/2.png");
    let path = temp.path().to_owned();
    drop(temp);
    assert!(!path.exists());
    let temp = extract(file.path(), next, |_| {}).unwrap();
    assert_eq!(std::fs::read(temp.path()).unwrap(), b"a/10.jpg");
}
