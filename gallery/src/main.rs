//! The g3-charts gallery: every chart, server-rendered then hydrated, in
//! light or dark (`?theme=dark`) and Material or iOS (`?mode=ios`).

use dioxus::prelude::*;
use g3_charts::prelude::*;
use g3_ui::{
    AppWrapper, Card, ComponentMode, Content, ContentWidth, Header, Look, SegmentButton,
    SegmentGroup, Text, TextTone, TextVariant, Theme, reveal_theme,
};

mod data;

const GALLERY_CSS: Asset = asset!(
    "/assets/gallery.css",
    AssetOptions::css().with_static_head(true)
);

#[derive(Clone, Debug, PartialEq, Routable)]
enum Route {
    #[route("/?:theme&:mode")]
    Gallery { theme: String, mode: String },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}

#[component]
fn Gallery(theme: ReadSignal<String>, mode: ReadSignal<String>) -> Element {
    let mut dark = use_signal(|| theme() == "dark");
    let mut appearance = use_signal(|| {
        if mode() == "ios" {
            ComponentMode::Ios
        } else {
            ComponentMode::Md
        }
    });
    let mut origin = use_signal(|| None::<(f64, f64)>);
    let mut revealing = use_signal(|| false);
    use_effect(move || dark.set(theme() == "dark"));
    use_effect(move || {
        appearance.set(if mode() == "ios" {
            ComponentMode::Ios
        } else {
            ComponentMode::Md
        });
    });

    let app_theme = gallery_theme(dark());
    let record_origin = move |event: PointerEvent| {
        let point = event.client_coordinates();
        origin.set(Some((point.x, point.y)));
    };
    let change_theme = move |next: bool| {
        if revealing() {
            return;
        }
        revealing.set(true);
        let point = *origin.peek();
        spawn(async move {
            reveal_theme(point, move || dark.set(next)).await;
            revealing.set(false);
        });
    };
    let change_look = move |next: ComponentMode| {
        if revealing() {
            return;
        }
        revealing.set(true);
        let point = *origin.peek();
        spawn(async move {
            reveal_theme(point, move || appearance.set(next)).await;
            revealing.set(false);
        });
    };
    let usd = ValueFormat::Currency {
        symbol: "$",
        decimals: 0,
    };
    let pct = ValueFormat::Percent { decimals: 1 };

    rsx! {
        document::Link { rel: "stylesheet", href: GALLERY_CSS }
        ChartStyles {}
        AppWrapper { theme: app_theme, mode: appearance(), class: "gallery-app",
            Header { title: "g3-charts",
                toolbar: rsx! {
                    div { class: "gallery-controls", onpointerdown: record_origin,
                        div { class: "gallery-control",
                            Text { variant: TextVariant::Caption, tone: TextTone::Secondary, "Theme" }
                            SegmentGroup { value: dark, aria_label: "Theme", defer_selection: true, onchange: change_theme,
                                SegmentButton { value: false, disabled: revealing(), "Light" }
                                SegmentButton { value: true, disabled: revealing(), "Dark" }
                            }
                        }
                        div { class: "gallery-control",
                            Text { variant: TextVariant::Caption, tone: TextTone::Secondary, "Look" }
                            SegmentGroup { value: appearance, aria_label: "Look", defer_selection: true, onchange: change_look,
                                SegmentButton { value: ComponentMode::Ios, disabled: revealing(), "iOS" }
                                SegmentButton { value: ComponentMode::Md, disabled: revealing(), "Material" }
                            }
                        }
                    }
                },
            }
            Content { width: ContentWidth::Full, class: "gallery-content",
                div { class: "gallery-summary",
                    Card { class: "gallery-stat",
                        Text { variant: TextVariant::Caption, tone: TextTone::Secondary, "Invested" }
                        Text { variant: TextVariant::Title, class: "gallery-stat-value", "$100,000" }
                    }
                    Card { class: "gallery-stat",
                        Text { variant: TextVariant::Caption, tone: TextTone::Secondary, "Asset classes" }
                        Text { variant: TextVariant::Title, class: "gallery-stat-value", "4" }
                    }
                    Card { class: "gallery-stat",
                        Text { variant: TextVariant::Caption, tone: TextTone::Secondary, "Monthly deposit" }
                        Text { variant: TextVariant::Title, class: "gallery-stat-value", "$1,000" }
                    }
                }
                div { class: "gallery-grid",
                    Card { title: "Asset allocation", subtitle: "Holdings by asset class", class: "gallery-allocation",
                        Donut {
                            slices: data::classes(),
                            title: "Holdings by asset class",
                            description: "US stocks are just over half of the portfolio.",
                            format: usd,
                            center_label: "Invested",
                        }
                    }
                    div { class: "gallery-history",
                        Card { title: "Portfolio value", subtitle: "Five years of daily values",
                            LineChart {
                                series: data::history(1_826),
                                title: "Portfolio value and contributions",
                                description: "Daily value since January 2021, with the total paid in.",
                                y_format: usd,
                                height: "22rem",
                            }
                        }
                    }
                    Card { title: "Pie",
                        Donut {
                            slices: data::classes(),
                            title: "Holdings by asset class, as a pie",
                            hole: 0.0,
                            format: usd,
                        }
                    }
                    Card { title: "Sunburst: target vs actual",
                        Sunburst {
                            root: data::target(),
                            actual: Some(data::actual()),
                            title: "Target allocation against holdings",
                            description: "Inner rings are asset classes, outer rings funds. Thin bands show what is held.",
                            format: pct,
                            center_label: "Target",
                        }
                    }
                    Card { title: "Bullet: weight vs target",
                        TargetBars {
                            rows: data::weights(),
                            title: "Fund weights against targets",
                            format: pct,
                            on_select: move |_| {},
                        }
                    }
                    Card { title: "Grouped",
                        TargetBars {
                            rows: data::weights(),
                            title: "Fund weights against targets, grouped",
                            variant: TargetBarVariant::Grouped,
                            format: pct,
                        }
                    }
                    Card { title: "Drift",
                        TargetBars {
                            rows: data::weights(),
                            title: "Drift from target",
                            variant: TargetBarVariant::Drift,
                            format: pct,
                        }
                    }
                    div { class: "gallery-wide",
                        Card { title: "Stress: 10,000 points",
                            LineChart {
                                series: data::stress(10_000),
                                title: "One week of minute prices",
                                y_format: ValueFormat::Number { decimals: 2 },
                                y_domain: YDomain::Auto,
                            }
                        }
                    }
                    Card { title: "Sparklines",
                        for (seed, fund, drift) in [(3_u64, "VTI", 0.002), (5, "VEA", -0.001), (9, "BND", 0.0003)] {
                            div { key: "{fund}", class: "gallery-holding",
                                span { "{fund}" }
                                Sparkline {
                                    values: data::closes(seed, drift),
                                    label: "{fund}, last 30 days",
                                    area: true,
                                    format: ValueFormat::Number { decimals: 2 },
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Shared surface treatment; colors stay with g3-ui's light and dark themes.
fn gallery_theme(dark: bool) -> Theme {
    let mut theme = if dark {
        Theme::default_dark()
    } else {
        Theme::default_light()
    };
    theme.look = Look {
        background: Some("radial-gradient(ellipse at 50% 0%, color-mix(in srgb, var(--g3-color-accent) 7%, transparent), transparent 65%)".into()),
        card_radius: Some("1.25rem".into()),
        card_border: Some("1px solid color-mix(in srgb, var(--g3-color-border) 65%, transparent)".into()),
        card_shadow: Some("0 12px 32px color-mix(in srgb, var(--g3-color-text) 6%, transparent)".into()),
        ..Look::default()
    };
    theme
}
