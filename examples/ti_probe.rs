use cpui::{Context, Offscreen, Theme};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut target = Offscreen::with_fonts(300.0, 80.0, 1.0, &pi_cpui::fonts::font_set())?;
    let mut ctx = Context::new(Theme::dark());
    struct A { val: String }
    impl cpui::App for A {
        fn ui(&mut self, ui: &mut cpui::Ui<'_>) {
            ui.column().w(280).h(60).bg(cpui::Color::hex(0x242424)).p(8).children(|ui| {
                ui.text_input(&mut self.val).unframed().w_fill();
            });
        }
    }
    let mut app = A { val: "cpa".into() };
    ctx.frame(&mut target, &mut app);
    let snap = target.snapshot();
    let mx = snap.pixels.iter().map(|p| (*p >> 16 & 0xff).max(*p >> 8 & 0xff).max(*p & 0xff)).max();
    println!("max={:?} fg={:?}", mx, Theme::dark().foreground);
    Ok(())
}
