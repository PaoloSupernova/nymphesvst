#![windows_subsystem = "windows"]
use eframe::egui::*;
use launcher::catalog::{newer, Catalog, Synth};
use launcher::install::{apply_args, Places, Status};
use launcher::worker::{self, Job, News};
use std::collections::{BTreeMap, HashMap};
use std::sync::mpsc::{channel, Receiver, Sender};

const SKY: Color32 = Color32::from_rgb(17, 19, 26);
const CARD: Color32 = Color32::from_rgb(28, 31, 41);
const LINE: Color32 = Color32::from_rgb(48, 53, 68);
const TEXT: Color32 = Color32::from_rgb(236, 234, 226);
const DIM: Color32 = Color32::from_rgb(158, 163, 178);
const STAR: Color32 = Color32::from_rgb(255, 180, 84);
const ALERT: Color32 = Color32::from_rgb(255, 138, 122);

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().is_some_and(|a| a == "--apply") {
        std::process::exit(apply_args(&Places::system().vst3, &args[1..]));
    }
    let icon = eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("icon");
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size([1060.0, 790.0]).with_min_inner_size([420.0, 420.0]).with_icon(icon),
        ..Default::default()
    };
    if let Err(e) = eframe::run_native("Supernova Synths", options, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx))))) {
        let text = format!("Supernova Synths couldn't open its window. Updating your graphics driver may help.\n\n{e}");
        #[cfg(windows)]
        launcher::install::windows::alert(&text);
        eprintln!("{text}");
        std::process::exit(1);
    }
}

struct App {
    jobs: Sender<Job>,
    news: Receiver<News>,
    catalog: Option<Catalog>,
    state: BTreeMap<String, Status>,
    pictures: HashMap<String, TextureHandle>,
    progress: BTreeMap<String, f32>,
    message: (String, bool),
    busy: bool,
    vst3: std::path::PathBuf,
}

impl App {
    fn new(ctx: &Context) -> Self {
        let mut fonts = FontDefinitions::default();
        for (name, data) in [
            ("medium", include_bytes!("../../../shared/fonts/ChakraPetch-Medium.ttf").as_slice()),
            ("semi", include_bytes!("../../../shared/fonts/ChakraPetch-SemiBold.ttf").as_slice()),
        ] {
            fonts.font_data.insert(name.into(), FontData::from_static(data).into());
            let fallback = fonts.families[&FontFamily::Proportional].clone();
            fonts.families.insert(FontFamily::Name(name.into()), [vec![name.to_string()], fallback].concat());
        }
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "medium".into());
        ctx.set_fonts(fonts);
        ctx.set_theme(Theme::Dark);
        ctx.style_mut(|s| {
            let v = &mut s.visuals;
            v.override_text_color = Some(TEXT);
            v.window_fill = CARD;
            v.window_stroke = Stroke::new(1.0f32, LINE);
            v.widgets.inactive.weak_bg_fill = LINE;
            v.widgets.hovered.weak_bg_fill = Color32::from_rgb(64, 70, 89);
            v.selection.bg_fill = STAR;
            s.spacing.button_padding = vec2(14.0, 7.0);
        });
        let places = Places::system();
        let vst3 = places.vst3.clone();
        let ((jobs, todo), (tell, news)) = (channel(), channel());
        let wake = ctx.clone();
        std::thread::spawn(move || worker::run(places, todo, tell, move || wake.request_repaint()));
        let mut app = Self {
            jobs, news, catalog: None, state: BTreeMap::new(), pictures: HashMap::new(), progress: BTreeMap::new(),
            message: Default::default(), busy: false, vst3,
        };
        app.start(Job::Check, "Checking for updates...");
        app
    }

    fn start(&mut self, job: Job, say: &str) {
        self.busy = true;
        self.message = (say.into(), false);
        let _ = self.jobs.send(job);
    }

    fn listen(&mut self, ctx: &Context) {
        while let Ok(n) = self.news.try_recv() {
            match n {
                News::List(c, state) => (self.catalog, self.state) = (Some(c), state),
                News::Picture(id, img) => {
                    let size = [img.width() as usize, img.height() as usize];
                    let tex = ctx.load_texture(&id, ColorImage::from_rgba_unmultiplied(size, &img), TextureOptions::LINEAR);
                    self.pictures.insert(id, tex);
                }
                News::Progress(id, p) => {
                    self.progress.insert(id, p);
                }
                News::Done(text, problem) => {
                    self.busy = false;
                    self.progress.clear();
                    self.message = (text, problem);
                }
                News::Quit => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    fn outdated(&self, s: &Synth) -> bool {
        match self.state.get(&s.id) {
            Some(Status::Version(v)) => newer(&s.version, v),
            Some(Status::ByHand) => true,
            _ => false,
        }
    }
}

fn bold(text: impl Into<String>, size: f32) -> RichText {
    RichText::new(text).font(FontId::new(size, FontFamily::Name("semi".into())))
}
/// The one strong button on a card or bar
fn strong(ui: &mut Ui, on: bool, text: &str) -> Response {
    ui.add_enabled(on, Button::new(bold(text, 14.0).color(SKY)).fill(STAR).min_size(vec2(84.0, 32.0)))
}

/// The star from the icon: eight points, long and short by turns
fn star(p: &Painter, c: Pos2, r: f32) {
    for i in 0..8 {
        let a = i as f32 * std::f32::consts::TAU / 8.0;
        let (long, wide) = if i % 2 == 0 { (r, r * 0.17) } else { (r * 0.55, r * 0.12) };
        let (d, n) = (vec2(a.sin(), -a.cos()), vec2(a.cos(), a.sin()));
        p.add(Shape::convex_polygon(vec![c + d * long, c + n * wide, c - n * wide], STAR, Stroke::NONE));
    }
    p.circle_filled(c, r * 0.24, STAR);
}

impl eframe::App for App {
    fn update(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.listen(ctx);
        let pad = Margin::symmetric(24, 16);
        TopBottomPanel::top("top").frame(Frame::new().fill(SKY).inner_margin(pad)).show_separator_line(false).show(ctx, |ui| self.header(ui));
        TopBottomPanel::bottom("bottom").frame(Frame::new().fill(SKY).inner_margin(Margin::symmetric(24, 12))).show_separator_line(false).show(ctx, |ui| self.footer(ui));
        CentralPanel::default().frame(Frame::new().fill(SKY).inner_margin(Margin::symmetric(24, 0))).show(ctx, |ui| {
            ScrollArea::vertical().auto_shrink(false).show(ui, |ui| self.cards(ui));
        });
    }
}

impl App {
    fn header(&mut self, ui: &mut Ui) {
        ui.horizontal(|ui| {
            let (r, _) = ui.allocate_exact_size(vec2(34.0, 34.0), Sense::hover());
            star(ui.painter(), r.center(), 17.0);
            ui.label(bold("Supernova Synths", 26.0));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let old: Vec<String> = self.catalog.iter().flat_map(|c| &c.synths).filter(|s| self.outdated(s)).map(|s| s.id.clone()).collect();
                if old.len() > 1 && strong(ui, !self.busy, &format!("Update all {}", old.len())).clicked() {
                    self.start(Job::Install(old), "Updating...");
                }
                if ui.add_enabled(!self.busy, Button::new("Check for updates").min_size(vec2(0.0, 32.0))).clicked() {
                    self.start(Job::Check, "Checking for updates...");
                }
            });
        });
        let update = self.catalog.as_ref().map(|c| c.launcher.version.clone()).filter(|v| newer(v, launcher::VERSION));
        if let Some(v) = update {
            ui.add_space(10.0);
            Frame::new().fill(CARD).corner_radius(8).inner_margin(Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.set_min_height(32.0);
                    ui.label(format!("Launcher {v} is out."));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| match self.progress.get("") {
                        Some(&p) => bar(ui, p, 160.0),
                        None => {
                            if ui.add_enabled(!self.busy, Button::new("Update and restart")).clicked() {
                                self.start(Job::UpdateLauncher, "Updating the launcher...");
                            }
                        }
                    });
                });
            });
        }
    }

    fn footer(&mut self, ui: &mut Ui) {
        ui.horizontal_wrapped(|ui| {
            let (text, problem) = &self.message;
            if !text.is_empty() {
                ui.label(RichText::new(text).color(if *problem { ALERT } else { TEXT }));
            } else {
                ui.label(RichText::new(format!("Plugins go in {}", self.vst3.display())).color(DIM).size(12.5));
            }
            ui.label(RichText::new(format!("Launcher {}", launcher::VERSION)).color(DIM).size(12.5));
        });
    }

    fn cards(&mut self, ui: &mut Ui) {
        const GAP: f32 = 16.0;
        let Some(c) = self.catalog.clone() else {
            ui.add_space(80.0);
            ui.vertical_centered(|ui| {
                if self.busy {
                    ui.label(RichText::new("Fetching the synth list").color(DIM));
                } else {
                    ui.label(bold("No synth list yet", 18.0));
                    ui.label(RichText::new("Connect to the internet, then choose Check for updates.").color(DIM));
                }
            });
            return;
        };
        let full = ui.available_width() - 12.0; // clear of the scroll bar
        let columns = ((full + GAP) / (300.0 + GAP)).floor().clamp(1.0, 4.0) as usize;
        let w = (full - GAP * (columns - 1) as f32) / columns as f32;
        ui.spacing_mut().item_spacing = vec2(GAP, GAP);
        for row in c.synths.chunks(columns) {
            ui.horizontal_top(|ui| {
                for s in row {
                    ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| self.card(ui, s, w));
                }
            });
        }
    }

    fn card(&mut self, ui: &mut Ui, s: &Synth, w: f32) {
        ui.spacing_mut().item_spacing = vec2(8.0, 6.0);
        Frame::new().fill(CARD).corner_radius(10).show(ui, |ui| {
            ui.set_width(w);
            let (r, _) = ui.allocate_exact_size(vec2(w, w * 0.66), Sense::hover());
            let round = CornerRadius { nw: 10, ne: 10, sw: 0, se: 0 };
            match self.pictures.get(&s.id) {
                Some(t) => {
                    // fill the frame, trimming the right or bottom edge where it overhangs
                    let (tex, want) = (t.size_vec2(), r.width() / r.height());
                    let have = tex.x / tex.y;
                    let trim = if have > want { vec2(1.0 - want / have, 0.0) } else { vec2(0.0, 1.0 - have / want) };
                    let uv = Rect::from_min_max(Pos2::ZERO, pos2(1.0 - trim.x, 1.0 - trim.y));
                    Image::new(t).uv(uv).corner_radius(round).paint_at(ui, r);
                }
                None => {
                    ui.painter().rect_filled(r, round, LINE);
                }
            }
            Frame::new().inner_margin(Margin { left: 16, right: 16, top: 8, bottom: 14 }).show(ui, |ui| {
                ui.set_width(w - 32.0);
                ui.label(bold(&s.name, 20.0));
                ui.label(RichText::new(&s.kind).color(STAR).size(13.0));
                // room for two lines on each card, so buttons line up
                ui.allocate_ui_with_layout(vec2(w - 32.0, 36.0), Layout::top_down(Align::Min), |ui| {
                    ui.set_min_height(36.0);
                    ui.label(RichText::new(&s.about).color(DIM).size(13.0));
                });
                ui.horizontal(|ui| self.actions(ui, s));
            });
        });
    }

    fn actions(&mut self, ui: &mut Ui, s: &Synth) {
        ui.set_min_height(34.0);
        if let Some(&p) = self.progress.get(&s.id) {
            return bar(ui, p, ui.available_width());
        }
        let state = self.state.get(&s.id).cloned().unwrap_or(Status::Missing);
        let old = self.outdated(s);
        let (label, note) = match &state {
            Status::Missing => ("Install", format!("Version {}", s.version)),
            Status::ByHand => ("Update", format!("To {}", s.version)),
            Status::Version(v) if old => ("Update", format!("{v} to {}", s.version)),
            Status::Version(v) => ("", format!("Installed, {v}")),
        };
        if s.files.here().is_none() {
            ui.label(RichText::new("Not available for this computer").color(DIM).size(13.0));
            return;
        }
        if !label.is_empty() && strong(ui, !self.busy, label).clicked() {
            self.start(Job::Install(vec![s.id.clone()]), &format!("Installing {}...", s.name));
        }
        ui.label(RichText::new(note).color(DIM).size(13.0));
        if state != Status::Missing {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add_enabled(!self.busy, Button::new(RichText::new("Remove").color(DIM).size(13.0)).frame(false)).clicked() {
                    self.start(Job::Remove(s.id.clone()), &format!("Removing {}...", s.name));
                }
            });
        }
    }
}

fn bar(ui: &mut Ui, p: f32, w: f32) {
    let text = if p > 1.0 { "Installing".to_string() } else { format!("Downloading {:.0}%", p * 100.0) };
    let (r, _) = ui.allocate_exact_size(vec2(w, 32.0), Sense::hover());
    ui.painter().rect_filled(r, 6.0, LINE);
    let mut done = r;
    done.set_width(w * p.clamp(0.0, 1.0));
    ui.painter().rect_filled(done, 6.0, Color32::from_rgb(140, 98, 46));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, FontId::proportional(13.0), TEXT);
}
