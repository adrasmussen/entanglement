use dioxus::prelude::*;

// the big header block of a page, in normal flow so it scrolls away.  reports whether any of
// it is still in view, which the page turns into the `compact` class of its .sticky-header
// (only the content of that row changes, never its height, so nothing shifts)
#[component]
pub fn PageHero(hero_visible: Signal<bool>, children: Element) -> Element {
    let mut hero_visible = hero_visible;
    rsx! {
        div {
            class: "page-hero",
            onvisible: move |evt: VisibleEvent| {
                let visible = evt.data().is_intersecting().unwrap_or(true);
                if *hero_visible.peek() != visible {
                    hero_visible.set(visible);
                }
            },
            {children}
        }
    }
}

// class of the sticky row for the hero's visibility
pub fn sticky_class(hero_visible: bool) -> &'static str {
    if hero_visible {
        "sticky-header"
    } else {
        "sticky-header compact"
    }
}

#[derive(Clone, PartialEq, Props)]
pub struct CompactSearchBarProps {
    search_signal: Signal<String>,
    placeholder: &'static str,
}

#[component]
pub fn CompactSearchBar(props: CompactSearchBarProps) -> Element {
    let mut search_signal = props.search_signal;
    let placeholder = props.placeholder;

    rsx! {
        div { class: "search-bar",
            form {
                class: "form-group",
                style: "width: 100%;",
                onsubmit: move |event| async move {
                    let filter = match event.values().get("search_filter") {
                        Some(val) => val.as_value(),
                        None => String::from(""),
                    };
                    search_signal.set(filter.clone());
                },
                div { style: "display: flex; gap: var(--space-2); align-items: center;",
                    input {
                        class: "form-input",
                        r#type: "text",
                        name: "search_filter",
                        value: "{search_signal()}",
                        maxlength: "{api::query::MAX_FILTER_CHARS}",
                        placeholder: "{placeholder}",
                        style: "flex: 1;",
                    }
                    button { class: "btn btn-primary", r#type: "submit", "Search" }
                }
            }
        }
    }
}
