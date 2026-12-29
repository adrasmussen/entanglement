use std::collections::HashMap;

use dioxus::prelude::*;
use dioxus_router::prelude::*;

use crate::{
    Route,
    common::{
        paging::{CacheCfg, use_paged},
        query_ui::q_param,
        search::{GridScope, fetch_media_page, reconcile_media, search_opts},
    },
    components::{
        advanced::{AdvancedSearchTab, BulkEditMode, BulkEditTab, CollectionColorTab},
        media_grid::{GridDensityMenu, MediaGrid},
        modal::ModalBox,
        query_bar::{QueryBar, use_search_state},
        search::{PageHero, sticky_class},
        sidebar::AdvancedSidebar,
    },
    gallery::MEDIA_SEARCH_KEY,
};
use api::{
    media::{Media, SearchMediaReq},
    search::{SearchRequest, SearchResponse},
};

#[component]
pub fn GallerySearch(q: String) -> Element {
    let update_signal = use_signal(|| ());

    let nav = use_navigator();
    let on_commit = use_callback(move |text: String| {
        let _ = nav.replace(Route::GallerySearch { q: q_param(&text) });
    });
    let search = use_search_state(MEDIA_SEARCH_KEY, &q, on_commit);
    let media_search_signal = search.signal;
    let mut advanced_expanded = use_signal(|| false);
    let hero_visible = use_signal(|| true);
    let mut bulk_edit_signal = use_signal(|| None);
    let mut collection_color_signal = use_signal(HashMap::new);

    let paged = use_paged(
        move || media_search_signal.cloned(),
        update_signal,
        Some(CacheCfg::new(
            "gallery",
            |search: String, old: SearchResponse| async move {
                reconcile_media(GridScope::Gallery, &search, old).await
            },
        )),
        |search: String, offset, limit, with_total| async move {
            fetch_media_page(
                SearchRequest::Media(SearchMediaReq {
                    opts: search_opts(&search),
                }),
                offset,
                limit,
                with_total,
            )
            .await
        },
    );

    let search_req = use_callback(move |_: ()| {
        SearchRequest::Media(SearchMediaReq {
            opts: search_opts(&media_search_signal.peek()),
        })
    });

    let action_button = rsx! {
        div { style: "display: flex; align-items: center; gap: var(--space-2);",
            GridDensityMenu {}
            button {
                class: "btn btn-secondary",
                onclick: move |_| {
                    if advanced_expanded() {
                        bulk_edit_signal.set(None);
                        collection_color_signal.set(HashMap::new());
                    }
                    advanced_expanded.set(!advanced_expanded());
                },

                if advanced_expanded() {
                    "Hide Advanced"
                } else {
                    "Advanced"
                }
            }
        }
    };

    rsx! {
        div { class: "container with-sticky",
            ModalBox { update_signal }

            PageHero { hero_visible,
                div {
                    class: "page-header",
                    style: "margin-bottom: var(--space-4);",
                    p { "Browse and search all accessible media" }
                }
            }

            div { class: sticky_class(hero_visible()),
                QueryBar::<Media> {
                    search,
                    title: "Gallery".to_owned(),
                    status: paged.pager.status(paged.items.read().len(), "results"),
                    count: paged.pager.count(paged.items.read().len()),
                    action_button,
                }

                AdvancedSidebar {
                    show_signal: advanced_expanded,
                    tabs: HashMap::from([
                        ("Advanced Search".to_owned(), rsx! {
                            AdvancedSearchTab::<Media> { search }
                        }),
                        ("Bulk Edit".to_owned(), rsx! {
                            BulkEditTab {
                                bulk_edit_signal,
                                search_req,
                                modes: Vec::from([BulkEditMode::EditTags, BulkEditMode::AddToCollection]),
                            }
                        }),
                        ("Collection Labels".to_owned(), rsx! {
                            CollectionColorTab { collection_color_signal }
                        }),
                    ]),
                }
            }

            div { class: "scrollable-content",
                MediaGrid {
                    items: paged.items,
                    window: paged.window,
                    pager: paged.pager,
                    bulk_edit_signal,
                    collection_color_signal,
                    source: Route::GallerySearch { q: q_param(&media_search_signal()) },
                    source_label: "Gallery".to_owned(),
                    empty: rsx! {
                        div { class: "empty-state",
                            p { "No media found matching your search criteria." }
                        }
                    },
                }
            }
        }
    }
}
