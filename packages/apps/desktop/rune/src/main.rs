#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use garage_rune::{state::State, theme, view};
use rune::{App, AppSpec, Cx, El};

fn view_fn(s: &State, cx: &mut Cx<State>) -> El {
    let kit = theme::linear_kit(s.theme.effective(cx.system_dark()));
    view::view(s, &kit)
}

fn main() {
    let spec = AppSpec {
        min_size: Some((760.0, 560.0)),
        ..AppSpec::without_init("Open Garage", (1024.0, 700.0), view_fn)
    };
    let app = App::new(spec);
    let handle = app.handle();
    app.init(move || State::new().with_handle(handle)).run();
}
