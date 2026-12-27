use rune::{Align, Color, El, ScrollSpec, Shape, TextStyle, canvas, col, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Switch, TextInput};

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

fn badge(content: impl Into<String>, color: Color, k: &Kit) -> El {
    row()
        .items_center()
        .shrink()
        .px(8.0)
        .py(3.0)
        .radius(999.0)
        .fill(theme::with_alpha(color, 0.13))
        .border(1.0, theme::with_alpha(color, 0.32))
        .child(
            text(content.into())
                .font(k.ty.caption())
                .color(color)
                .truncate(),
        )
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
                .items_start()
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
        .child(badge(format!("{} host", s.host), theme::accent(), k))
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
    let mut item = row()
        .key(format!("project-row-{}", project.slug))
        .w_full()
        .items_center()
        .gap(10.0)
        .px(12.0)
        .py(9.0)
        .radius(10.0)
        .on_press(move |s: &mut State| control::select(s, &slug));
    if selected {
        item = item
            .fill(theme::with_alpha(theme::accent(), 0.12))
            .border(1.0, theme::with_alpha(theme::accent(), 0.4));
    } else {
        item = item.fill(k.c.layer_01).border(1.0, k.c.border_muted);
    }
    item.child(
        col()
            .items_start()
            .grow(1.0)
            .min_w(0.0)
            .child(
                text(project.title.clone())
                    .font(k.ty.small)
                    .color(k.c.text_base)
                    .truncate(),
            )
            .child(
                text(project.section.clone())
                    .font(k.ty.caption())
                    .color(k.c.text_faint)
                    .truncate(),
            ),
    )
    .child(
        text(format!("{}", project.assets.len()))
            .font(k.ty.caption())
            .color(k.c.text_faint),
    )
}

fn project_list(s: &State, k: &Kit) -> El {
    let visible = control::visible_projects(s);
    let mut children = vec![
        row()
            .w_full()
            .items_center()
            .child(label(format!("{} apps", visible.len()), k))
            .child(el().grow(1.0))
            .child(
                Switch::new(s.hide_empty)
                    .label("Hide empty")
                    .on_toggle(|s: &mut State| control::toggle_hide_empty(s))
                    .build(k),
            ),
    ];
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
        .key("project-sidebar")
        .w(320.0)
        .h_full()
        .min_h(0.0)
        .items_start()
        .child(
            col()
                .key("project-sidebar-scroll")
                .grow(1.0)
                .flex_basis(0.0)
                .min_h(0.0)
                .w_full()
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .key("project-sidebar-rows")
                        .w_full()
                        .items_start()
                        .gap(8.0)
                        .padding(2.0)
                        .children(children),
                ),
        )
}

fn compatibility_badge(asset: &garage_core::Asset, k: &Kit) -> El {
    use garage_core::AssetKind;

    match asset.kind {
        AssetKind::Mobile => badge("device", theme::cyan(), k),
        AssetKind::Browser | AssetKind::Extension | AssetKind::Model | AssetKind::Other => {
            badge("universal", theme::cyan(), k)
        }
        _ if garage_core::compatible_host(asset) => badge("this host", theme::success(), k),
        _ => badge("other host", theme::warning(), k),
    }
}

fn asset_card(s: &State, asset: &garage_core::Asset, k: &Kit) -> El {
    let asset_label = asset.label.clone();
    let installable = asset.kind.installable();
    let compatible = garage_core::compatible_host(asset);
    let border = if compatible {
        theme::with_alpha(theme::accent(), 0.34)
    } else {
        k.c.border_muted
    };
    let mut footer = row()
        .w_full()
        .items_center()
        .gap(8.0)
        .child(
            text(control::format_size(asset.size))
                .font(k.ty.caption())
                .color(k.c.text_faint),
        )
        .child(el().grow(1.0));
    if installable {
        footer = footer.child(
            Button::new("Install")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .disabled(s.installing || !compatible)
                .on_press(move |s: &mut State| control::install_asset(s, Some(&asset_label)))
                .build(k),
        );
    } else {
        footer = footer.child(
            text("download only")
                .font(k.ty.caption())
                .color(k.c.text_faint),
        );
    }
    col()
        .key(format!("asset-card-{}", asset.label))
        .w_full()
        .items_start()
        .gap(8.0)
        .padding(12.0)
        .fill(theme::with_alpha(k.c.bg_deep, 0.46))
        .border(1.0, border)
        .radius(12.0)
        .clip_rounded(12.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(6.0)
                .child(badge(control::kind_badge(asset.kind), theme::cyan(), k))
                .child(el().grow(1.0))
                .child(compatibility_badge(asset, k)),
        )
        .child(
            text(asset.label.clone())
                .font(k.ty.mono)
                .color(k.c.text_base)
                .truncate_middle(),
        )
        .child(footer)
}

fn asset_cards(s: &State, assets: &[&garage_core::Asset], k: &Kit) -> El {
    let cards = assets
        .iter()
        .map(|asset| asset_card(s, asset, k))
        .collect::<Vec<_>>();
    el().w_full()
        .auto_fit_columns(250.0)
        .gap(10.0)
        .children(cards)
}

fn asset_subsection(
    s: &State,
    section: control::AssetSection,
    assets: &[&garage_core::Asset],
    k: &Kit,
) -> El {
    col()
        .w_full()
        .items_start()
        .gap(8.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text(section.title())
                        .font(heading(13.0, 620.0))
                        .color(k.c.text_base),
                )
                .child(el().grow(1.0))
                .child(
                    text(format!("{}", assets.len()))
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                ),
        )
        .child(asset_cards(s, assets, k))
}

fn asset_section_card(
    s: &State,
    project: &garage_core::Project,
    group: control::AssetGroup,
    k: &Kit,
) -> Option<El> {
    let assets = control::assets_in_group(project, group);
    if assets.is_empty() {
        return None;
    }
    let mut children = vec![label(format!("{} · {}", group.title(), assets.len()), k)];
    for section in group.sections() {
        let section_assets = assets
            .iter()
            .copied()
            .filter(|asset| control::asset_section(asset) == *section)
            .collect::<Vec<_>>();
        if section_assets.is_empty() {
            continue;
        }
        if group == control::AssetGroup::Other {
            children.push(asset_cards(s, &section_assets, k));
        } else {
            children.push(asset_subsection(s, *section, &section_assets, k));
        }
    }
    Some(card(children, k))
}

fn recommendation_card(
    s: &State,
    project: &garage_core::Project,
    asset: &garage_core::Asset,
    k: &Kit,
) -> El {
    let slug = project.slug.clone();
    col()
        .key(format!("recommendation-{}", project.slug))
        .w_full()
        .items_start()
        .gap(8.0)
        .padding(12.0)
        .fill(theme::with_alpha(k.c.bg_deep, 0.46))
        .border(1.0, theme::with_alpha(theme::accent(), 0.34))
        .radius(12.0)
        .clip_rounded(12.0)
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text(project.title.clone())
                        .font(heading(14.0, 620.0))
                        .color(k.c.text_base)
                        .truncate()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0),
                )
                .child(badge(control::kind_badge(asset.kind), theme::cyan(), k)),
        )
        .child(
            text(project.section.clone())
                .font(k.ty.caption())
                .color(k.c.text_faint)
                .truncate(),
        )
        .child(
            text(asset.label.clone())
                .font(k.ty.mono)
                .color(k.c.text_muted)
                .truncate_middle(),
        )
        .child(
            row()
                .w_full()
                .items_center()
                .gap(8.0)
                .child(
                    text(control::format_size(asset.size))
                        .font(k.ty.caption())
                        .color(k.c.text_faint),
                )
                .child(el().grow(1.0))
                .child(
                    Button::new("Install")
                        .variant(ButtonVariant::Outline)
                        .control_size(ControlSize::Small)
                        .disabled(s.installing)
                        .on_press(move |s: &mut State| control::install_project_best(s, &slug))
                        .build(k),
                ),
        )
}

fn recommendations_card(s: &State, project: &garage_core::Project, k: &Kit) -> Option<El> {
    let recommendations = control::recommended_projects(project, 3);
    if recommendations.is_empty() {
        return None;
    }
    let cards = recommendations
        .into_iter()
        .filter_map(|recommended| {
            control::best_installable_asset(recommended)
                .map(|asset| recommendation_card(s, recommended, asset, k))
        })
        .collect::<Vec<_>>();
    if cards.is_empty() {
        return None;
    }
    Some(card(
        vec![
            label("Recommended for this host", k),
            el().w_full()
                .auto_fit_columns(200.0)
                .gap(10.0)
                .children(cards),
        ],
        k,
    ))
}

fn info_card(s: &State, project: &garage_core::Project, k: &Kit) -> El {
    let mut children = vec![
        label("Info", k),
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
        row()
            .w_full()
            .items_center()
            .gap(8.0)
            .child(badge(project.section.clone(), theme::cyan(), k))
            .child(el().grow(1.0))
            .child(badge(s.host.clone(), theme::accent(), k)),
    ];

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
            text(format!(
                "No installable assets detected for {} — use the project page instead.",
                s.host
            ))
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

fn detail_pane(s: &State, k: &Kit) -> El {
    let Some(project) = s.selected_project() else {
        return card(
            vec![
                label("Details", k),
                text("Select an app from the sidebar.")
                    .font(k.ty.small)
                    .color(k.c.text_faint),
            ],
            k,
        );
    };

    let mut cards = vec![info_card(s, project, k)];
    if let Some(recommendations) = recommendations_card(s, project, k) {
        cards.push(recommendations);
    }
    for group in control::AssetGroup::ORDER {
        if let Some(section) = asset_section_card(s, project, group, k) {
            cards.push(section);
        }
    }
    col()
        .key("project-detail-cards")
        .w_full()
        .items_start()
        .gap(14.0)
        .children(cards)
}

pub fn view(s: &State, k: &Kit) -> El {
    col()
        .w_full()
        .h_full()
        .min_h(0.0)
        .gap(14.0)
        .px(18.0)
        .pt(36.0)
        .pb(18.0)
        .fill(k.c.page)
        .child(header(s, k))
        .child(toolbar(s, k))
        .child(
            row()
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .gap(14.0)
                .child(project_list(s, k))
                .child(
                    col()
                        .key("project-detail-scroll")
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0)
                        .h_full()
                        .min_h(0.0)
                        .scroll(ScrollSpec::default())
                        .child(detail_pane(s, k)),
                ),
        )
}

pub fn alignment() -> Align {
    Align::Start
}
