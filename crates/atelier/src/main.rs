use atelier::Atelier;
use atelier_ui::load_theme;
use gpui_kit::{
    component::{Theme, ThemeMode},
    *,
};

fn main() {
    application().with_assets(assets::Assets).run(|cx| {
        init(cx);
        Theme::change(ThemeMode::Dark, None, cx);
        load_theme(cx);

        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();

        open_window(
            WindowOptions {
                app_id: Some(Atelier::IDENTIFIER.into()),
                titlebar: Some(TitlebarOptions {
                    title: Some(Atelier::NAME.into()),
                    ..Default::default()
                }),
                ..Default::default()
            },
            cx,
            |window, cx| {
                cx.activate(true);
                window.activate_window();
                cx.new(|cx| Atelier::new(window, cx))
            },
        )
        .detach_and_log_err(cx);
    });
}
