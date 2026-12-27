use rune::{Align, Color, El, ScrollSpec, Shape, TextStyle, canvas, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, TextInput};

use crate::control;
use crate::state::State;
use crate::theme;

fn heading(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(size * 1.15)
}

fn card(children: Vec<El>, k: &Kit) -> El {
    col()
        .w_full()
        .gap(12.0)
        .padding(16.0)
        .fill(k.c.layer_01)
        .border(1.0, k.c.border_muted)
        .radius(16.0)
        .clip_rounded(16.0)
        .shadow(10.0, 28.0, theme::with_alpha(Color::BLACK, 0.16))
        .children(children)
}

fn label(content: impl Into<String>, k: &Kit) -> El {
    text(content.into().to_uppercase())
        .font(k.ty.caption().tracking(0.8))
        .color(k.c.text_faint)
        .truncate()
}

// Phosphor PiGarage glyph — same source as assets/branding/svg.
const LOGO_PATH: &str = "M240,192h-8V98.67a16,16,0,0,0-7.12-13.31l-88-58.67a16,16,0,0,0-17.75,0l-88,58.67A16,16,0,0,0,24,98.67V192H16a8,8,0,0,0,0,16H240a8,8,0,0,0,0-16ZM40,98.67,128,40l88,58.66V192H192V136a8,8,0,0,0-8-8H72a8,8,0,0,0-8,8v56H40ZM176,144v16H136V144Zm-56,16H80V144h40ZM80,176h40v16H80Zm56,0h40v16H136Z";

fn logo(_k: &Kit) -> El {
    let glyph = Shape::new().fill_svg(LOGO_PATH, Color::BLACK);
    col()
        .size(42.0, 42.0)
        .center()
        .fill(Color::WHITE)
        .radius(12.0)
        .child(
            canvas(glyph.view_box(256.0, 256.0))
                .key("mark")
                .size(30.0, 30.0),
        )
}

fn header(s: &State, k: &Kit) -> El {
    row()
        .w_full()
        .items_center()
        .gap(12.0)
        .child(logo(k))
        .child(
            col()
                .gap(2.0)
                .child(
                    text("Open Garage")
                        .font(heading(21.0, 650.0))
                        .color(k.c.text_base),
                )
                .child(
                    text("The fleet storefront — every app, one click away")
                        .font(k.ty.caption())
                        .color(k.c.text_faint)
                        .truncate(),
                ),
        )
        .child(el().grow(1.0))
        .child(
            Button::new(s.theme.label())
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .on_press(|s: &mut State| s.theme = s.theme.cycle())
                .build(k),
        )
}

fn toolbar(s: &State, k: &Kit) -> El {
    let search = TextInput::new(&s.query)
        .label("Search")
        .placeholder("filter apps…")
        .width(None)
        .on_edit(|s: &mut State| {
            control::on_query_edit(s);
            &mut s.query
        })
        .build(k);
    row()
        .w_full()
        .items_end()
        .gap(8.0)
        .child(search.grow(1.0).flex_basis(0.0))
        .child(
            Button::new(s.kind.label())
                .variant(ButtonVariant::Outline)
                .on_press(|s: &mut State| control::cycle_kind(s))
                .build(k),
        )
}

fn project_row(project: &garage_core::Project, selected: bool, k: &Kit) -> El {
    let slug = project.slug.clone();
    let caption = format!("{}  ·  {}", project.title, project.section);
    Button::new(caption)
        .variant(if selected {
            ButtonVariant::Outline
        } else {
            ButtonVariant::Ghost
        })
        .on_press(move |s: &mut State| control::select(s, &slug))
        .build(k)
        .w_full()
}

fn project_list(s: &State, k: &Kit) -> El {
    let visible = control::visible_projects(s);
    let mut children = vec![label(format!("{} apps", visible.len()), k)];
    if visible.is_empty() {
        children.push(
            text("No apps match the current filter.")
                .font(k.ty.small)
                .color(k.c.text_faint),
        );
    }
    for project in visible {
        let selected = s.selected.as_deref() == Some(project.slug.as_str());
        children.push(project_row(project, selected, k));
    }
    col()
        .w_full()
        .gap(6.0)
        .padding(4.0)
        .children(children)
        .scroll(ScrollSpec::default())
        .w(320.0)
        .h_full()
}

fn asset_rows(s: &State, project: &garage_core::Project, k: &Kit) -> Vec<El> {
    let mut rows = Vec::new();
    for asset in &project.assets {
        let asset_label = asset.label.clone();
        let installable = asset.kind.installable();
        let mut line = row()
            .w_full()
            .items_center()
            .gap(8.0)
            .child(
                text(control::kind_badge(asset.kind))
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .w(64.0)
                    .truncate(),
            )
            .child(
                text(format!(
                    "{} · {}",
                    asset.label,
                    control::format_size(asset.size)
                ))
                .font(k.ty.mono)
                .color(k.c.text_base)
                .truncate()
                .grow(1.0)
                .flex_basis(0.0),
            );
        if installable {
            line = line.child(
                Button::new("Install")
                    .variant(ButtonVariant::Outline)
                    .control_size(ControlSize::Small)
                    .disabled(s.installing)
                    .on_press(move |s: &mut State| control::install_asset(s, Some(&asset_label)))
                    .build(k),
            );
        }
        rows.push(line);
    }
    rows
}

fn detail_pane(s: &State, k: &Kit) -> El {
    let Some(project) = s.selected_project() else {
        return card(
            vec![
                label("Details", k),
                text("Select an app from the list.")
                    .font(k.ty.small)
                    .color(k.c.text_faint),
            ],
            k,
        );
    };

    let mut children = vec![
        label("Details", k),
        text(project.title.clone())
            .font(heading(19.0, 620.0))
            .color(k.c.text_base),
        text(project.description.clone())
            .font(k.ty.small)
            .color(k.c.text_muted),
        row().w_full().items_center().gap(8.0).child(
            text(project.url.clone())
                .font(k.ty.caption())
                .color(theme::accent())
                .truncate()
                .grow(1.0)
                .flex_basis(0.0),
        ),
        label("Assets", k),
    ];
    children.extend(asset_rows(s, project, k));

    if control::installable(project) {
        children.push(
            Button::new(if s.installing {
                "Installing…"
            } else {
                "Install best match"
            })
            .variant(ButtonVariant::Submit)
            .disabled(s.installing)
            .on_press(|s: &mut State, _: &mut rune::Tx| control::install_selected(s))
            .build(k)
            .w_full(),
        );
    } else {
        children.push(
            text("No installable assets for this host — use the project page instead.")
                .font(k.ty.caption())
                .color(k.c.text_faint),
        );
    }

    if !s.error.is_empty() {
        children.push(
            text(&s.error)
                .font(k.ty.caption())
                .color(theme::danger())
                .truncate(),
        );
    } else if !s.notice.is_empty() {
        children.push(
            text(&s.notice)
                .font(k.ty.caption())
                .color(theme::success())
                .truncate(),
        );
    }
    card(children, k)
}

pub fn view(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .gap(14.0)
        .padding(18.0)
        .fill(k.c.page)
        .child(header(s, k))
        .child(toolbar(s, k))
        .child(
            row()
                .w_full()
                .h_full()
                .gap(14.0)
                .child(project_list(s, k))
                .child(
                    col()
                        .w_full()
                        .h_full()
                        .child(detail_pane(s, k))
                        .grow(1.0)
                        .flex_basis(0.0),
                )
                .grow(1.0)
                .flex_basis(0.0),
        )
}

pub fn alignment() -> Align {
    Align::Start
}
