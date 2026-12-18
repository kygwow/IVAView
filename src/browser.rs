use super::*;
use egui::{Color32, TextureHandle};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet},
    path::Path,
    sync::atomic::{AtomicUsize, Ordering::Relaxed},
};
pub fn natural(a: &str, b: &str) -> Ordering {
    let mut a = a.as_bytes();
    let mut b = b.as_bytes();
    while !a.is_empty() && !b.is_empty() {
        if a[0].is_ascii_digit() && b[0].is_ascii_digit() {
            let digits = |s: &[u8]| s.iter().take_while(|x| x.is_ascii_digit()).count();
            let (i, j) = (digits(a), digits(b));
            let trim = |s: &[u8]| s.iter().take_while(|&&x| x == b'0').count();
            let (u, v) = (&a[trim(&a[..i])..i], &b[trim(&b[..j])..j]);
            let ord = u.len().cmp(&v.len()).then(u.cmp(v)).then(i.cmp(&j));
            if !ord.is_eq() {
                return ord;
            }
            a = &a[i..];
            b = &b[j..];
        } else {
            let ord = a[0].to_ascii_lowercase().cmp(&b[0].to_ascii_lowercase());
            if !ord.is_eq() {
                return ord;
            }
            a = &a[1..];
            b = &b[1..];
        }
    }
    a.len().cmp(&b.len())
}
pub fn name(p: &Path) -> std::borrow::Cow<'_, str> {
    p.file_name().unwrap_or(p.as_os_str()).to_string_lossy()
}
pub fn scan(p: &Path) -> std::io::Result<(Vec<PathBuf>, Vec<PathBuf>)> {
    let mut files = vec![];
    let mut dirs = vec![];
    for e in p.read_dir()?.flatten() {
        let path = e.path();
        if e.file_type().is_ok_and(|ft| ft.is_dir()) {
            dirs.push(path)
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .is_some_and(|s| crate::mat::extensions().any(|ext| ext.eq_ignore_ascii_case(s)))
        {
            files.push(path)
        }
    }
    for list in [&mut files, &mut dirs] {
        list.sort_unstable_by(|a, b| natural(&name(a), &name(b)).then(a.cmp(b)));
    }
    Ok((files, dirs))
}
pub enum Update {
    Listing(
        PathBuf,
        usize,
        bool,
        std::io::Result<(Vec<PathBuf>, Vec<PathBuf>)>,
    ),
    Thumb(usize, PathBuf, Option<(egui::ColorImage, bool)>),
}
#[derive(Default)]
pub struct Browser {
    pub folder: PathBuf,
    pub choose_first: bool,
    pub files: Vec<PathBuf>,
    pub index: Option<usize>,
    pub pending: Option<isize>,
    pub first: usize,
    pub tree: bool,
    pub grid: bool,
    pub grid_cursor: Option<usize>,
    pub grid_focus: Option<(usize, usize)>,
    pub strip: bool,
    pub pinned: bool,
    pub tree_pin: bool,
    pub reveal_selection: bool,
    pub browse_strip: bool,
    pub notice: String,
    pub row_width: f32,
    pub rows: Vec<(usize, PathBuf)>,
    pub loading: HashMap<PathBuf, usize>,
    sequence: usize,
    pub children: HashMap<PathBuf, Vec<PathBuf>>,
    pub expanded: HashSet<PathBuf>,
    pub thumbs: HashMap<PathBuf, Option<(TextureHandle, bool)>>,
    pub last: Vec<PathBuf>,
    token: Arc<AtomicUsize>,
    background: prefs::Background,
    sender: Option<mpsc::Sender<(usize, Vec<PathBuf>, prefs::Background)>>,
}
impl Browser {
    pub(crate) fn select_path(&mut self, dir: &Path) {
        self.expanded.extend(dir.ancestors().map(Path::to_owned));
        self.folder = dir.to_owned();
        self.rows.clear();
        self.reveal_selection = true;
        self.notice.clear();
    }
    pub fn build_rows(&mut self) {
        if !self.rows.is_empty() || self.folder.as_os_str().is_empty() {
            return;
        }
        self.row_width = 0.;
        let chain: Vec<_> = self.folder.ancestors().collect();
        let mut stack = vec![(0, chain.last().unwrap().to_path_buf())];
        while let Some((depth, p)) = stack.pop() {
            if self.expanded.contains(&p) {
                let children = self.children.get(&p).map(Vec::as_slice).unwrap_or_default();
                // The selected path must remain reachable even before its parents are scanned.
                if let Some(next) = chain.iter().find(|q| q.parent() == Some(p.as_path())) {
                    if !children.iter().any(|c| c == *next) {
                        stack.push((depth + 1, next.to_path_buf()));
                    }
                }
                stack.extend(children.iter().rev().map(|c| (depth + 1, c.clone())));
            }
            self.rows.push((depth, p));
        }
    }
    pub fn toggle(&mut self, p: PathBuf, proxy: EventLoopProxy<Msg>) {
        self.rows.clear();
        if self.loading.contains_key(&p) {
            return;
        }
        if self.children.contains_key(&p) && self.expanded.remove(&p) {
            diagnostics::path("collapse", &p);
        } else {
            diagnostics::path("expand", &p);
            self.expanded.insert(p.clone());
            if !self.children.contains_key(&p) && !self.loading.contains_key(&p) {
                self.list(p, false, proxy);
            }
        }
    }
    pub fn list(&mut self, dir: PathBuf, select: bool, proxy: EventLoopProxy<Msg>) {
        self.sequence += 1;
        let id = self.sequence;
        self.loading.insert(dir.clone(), id);
        diagnostics::path(if select { "select" } else { "scan branch" }, &dir);
        diagnostics::event(format_args!("scan request={id} select={select}"));
        if select {
            self.select_path(&dir);
            self.files.clear();
            self.grid_focus = None;
            self.grid_cursor = None;
            self.index = None;
            self.first = 0;
            self.last.clear();
            self.thumbs.clear();
            self.token.fetch_add(1, Relaxed);
        }
        let path = dir.clone();
        if let Err(e) = std::thread::Builder::new()
            .name("folder-scan".into())
            .spawn(move || {
                let r = scan(&path);
                let _ = proxy.send_event(Msg::Browser(Update::Listing(path, id, select, r)));
            })
        {
            self.loading.remove(&dir);
            self.notice = e.to_string();
            diagnostics::event(format_args!("scan spawn failed {e}"));
        }
    }
    pub fn sync(&mut self, file: &Path, proxy: EventLoopProxy<Msg>) {
        let Some(parent) = file.parent() else { return };
        if parent != self.folder {
            self.pending = None;
            self.choose_first = false;
            self.browse_strip = false;
            self.list(parent.into(), true, proxy);
        }
        self.grid_cursor = None;
        self.index = self.files.iter().position(|x| x == file);
        self.first = self.index.unwrap_or(0).saturating_sub(2);
    }
    pub fn visible(
        &mut self,
        paths: Vec<PathBuf>,
        proxy: EventLoopProxy<Msg>,
        background: prefs::Background,
    ) {
        if self.background != background {
            self.background = background;
            self.thumbs.clear();
            self.last.clear();
            self.token.fetch_add(1, Relaxed);
        }
        if self.last == paths {
            return;
        }
        self.last = paths.clone();
        self.thumbs.retain(|p, _| paths.contains(p));
        let ids = self.token.clone();
        let id = ids.fetch_add(1, Relaxed) + 1;
        let jobs: Vec<_> = paths
            .into_iter()
            .filter(|p| !self.thumbs.contains_key(p))
            .collect();
        if jobs.is_empty() {
            return;
        }
        let sender = self.sender.get_or_insert_with(|| {
            let (tx, rx) = mpsc::channel::<(usize, Vec<PathBuf>, prefs::Background)>();
            std::thread::spawn(move || {
                while let Ok(job) = rx.recv() {
                    let (id, queue, background) = rx.try_iter().last().unwrap_or(job);
                    for p in queue {
                        if id != ids.load(Relaxed) {
                            break;
                        }
                        diagnostics::path("thumbnail", &p);
                        let im = thumbnail(&p, background);
                        if im.is_none() {
                            diagnostics::event(format_args!("thumbnail failed"));
                        }
                        if id == ids.load(Relaxed) {
                            let _ = proxy.send_event(Msg::Browser(Update::Thumb(id, p, im)));
                        }
                    }
                }
            });
            tx
        });
        let _ = sender.send((id, jobs, background));
    }
}
fn thumbnail(p: &Path, background: prefs::Background) -> Option<(egui::ColorImage, bool)> {
    let (f, stacked) = if mat::accepts(p) {
        if p.metadata().ok()?.len() > 32 * 1024 * 1024 {
            return None;
        }
        let doc = mat::Document::read(p, 64 * 1024 * 1024, false).ok()?;
        let s = doc.initial()?;
        (doc.frame(&s, 0).ok()?, s.count(&doc.nodes[s.id]) > 1)
    } else {
        Stack::thumbnail(p).ok()?
    };
    let scale = (160. / f.w as f32).min(112. / f.h as f32).min(1.);
    let w = (f.w as f32 * scale).round().max(1.) as usize;
    let h = (f.h as f32 * scale).round().max(1.) as usize;
    let mut data = vec![0; w * h];
    view::preview(
        &mut data,
        w,
        h,
        &f,
        &View {
            range: f.auto,
            ..Default::default()
        },
        background,
    );
    let pixels = data
        .into_iter()
        .map(|z| Color32::from_rgb((z >> 16) as u8, (z >> 8) as u8, z as u8))
        .collect();
    Some((
        egui::ColorImage {
            size: [w, h],
            pixels,
        },
        stacked,
    ))
}
impl App {
    pub fn folder(&mut self, p: PathBuf) {
        self.playing = false;
        self.tools.slides = None;
        self.nav.browse_strip = !self.nav.grid;
        self.error.clear();
        self.nav.pending = None;
        self.nav.choose_first = !self.nav.grid;
        self.nav.tree = true;
        self.nav.list(p, true, self.proxy.clone());
        self.nav.strip = !self.nav.grid;
    }
    pub fn update_browser(&mut self, msg: Update) {
        match msg {
            Update::Thumb(id, path, image) if id == self.nav.token.load(Relaxed) => {
                if let Some(gui) = &self.gui {
                    self.nav.thumbs.insert(
                        path,
                        image.map(|(i, stacked)| {
                            (
                                gui.egui_ctx().load_texture(
                                    "thumb",
                                    i,
                                    egui::TextureOptions::LINEAR,
                                ),
                                stacked,
                            )
                        }),
                    );
                }
            }
            Update::Listing(dir, id, select, result) => {
                if self.nav.loading.get(&dir) != Some(&id) {
                    return;
                }
                self.nav.loading.remove(&dir);
                self.nav.rows.clear();
                let (files, dirs) = match result {
                    Ok(v) => v,
                    Err(e) => {
                        diagnostics::event(format_args!("scan request={id} failed {e}"));
                        if !select || self.nav.folder == dir {
                            self.nav.notice = e.to_string();
                        }
                        if !select {
                            self.nav.expanded.remove(&dir);
                        }
                        if select && dir == self.nav.folder {
                            self.error = e.to_string();
                            if self.gpu.is_none() {
                                self.launch_gpu()
                            }
                        }
                        return;
                    }
                };
                diagnostics::event(format_args!(
                    "scan request={id} images={} folders={}",
                    files.len(),
                    dirs.len()
                ));
                self.nav.children.insert(dir.clone(), dirs);
                if select && dir == self.nav.folder {
                    self.nav.reveal_selection = true;
                    self.nav.notice.clear();
                    self.nav.files = files;
                    self.nav.index = self.nav.files.iter().position(|p| p == &self.file);
                    self.nav.first = self.nav.index.unwrap_or(0).saturating_sub(2);
                    if self.nav.files.is_empty() {
                        if self.nav.choose_first {
                            self.nav.notice = "No supported images here".into();
                            if self.frame.is_none() {
                                self.error = self.nav.notice.clone();
                            }
                        }
                        if self.gpu.is_none() {
                            self.launch_gpu()
                        }
                    } else if self.nav.choose_first
                        && (self.frame.is_none() || self.nav.index.is_none())
                    {
                        self.open(self.nav.files[0].clone());
                    } else if let Some(d) = self.nav.pending.take() {
                        self.next_file(d);
                    }
                }
            }
            _ => {}
        }
    }
    pub fn next_file(&mut self, d: isize) {
        if let Some(s) = &self.tools.archive {
            let next = s.step(d);
            if next.index != s.index {
                self.open_member(self.file.clone(), Some(next));
            }
            return;
        }
        if self.nav.files.is_empty() {
            self.nav.pending = Some(d);
            return;
        }
        let n = self.nav.files.len();
        let i = self.nav.index.unwrap_or(0);
        let j = if d == isize::MAX {
            n - 1
        } else if d == isize::MIN {
            0
        } else if d < 0 {
            (i + n - 1) % n
        } else {
            (i + 1) % n
        };
        if Some(j) != self.nav.index {
            self.open(self.nav.files[j].clone());
        }
    }
}
