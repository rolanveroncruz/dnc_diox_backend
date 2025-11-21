use dioxus::prelude::*;
use crate::components::text_field::Textfield;
#[derive(Props, Clone, PartialEq)]
pub struct AutocompleteProps {
    id: String,
    /// The text for the floating label.
    label: String,
    //The full list of options to filter
    items: Vec<String>,
    // Callback when an item is actually clicked
    on_select: EventHandler<String>,
}

// A simple list of data to mock an API or database
#[component]
pub fn Autocomplete(props: AutocompleteProps)->Element{
    // 1. State: Track what the user has typed and whether the dropdown is open
    let mut  search_text = use_signal(|| String::new());
    let mut is_open = use_signal(|| false);

    // 2. define special behaviors that make autocompletes different from text fields
    let onTextInput = move |evt:Event<FormData>|{
        search_text.set(evt.value());
        is_open.set(true);
    };
    let onFocus = move |_:FocusEvent| is_open.set(true);


    // 3. Efficiently calculate the filtered list based on search_text
    let filtered_items = use_memo(move || {
        let query = search_text.read().to_lowercase();
        if query.is_empty() {
            return props.items.clone();
        }
        props
            .items
            .iter()
            .filter(|item| item.to_lowercase().contains(&query))
            .cloned()
            .collect::<Vec<_>>()
    });

    rsx!{
    // "relative" is crucial here so the absolute dropdown positions relative to this container
        div {
                class:["relative",
                    "w-72",
                    "max-w-full"
                    ].join(" "),

        // The input field
            Textfield {
                id:props.id.clone(),
                label: props.label.clone(),
                value: search_text.clone(),
                on_input: onTextInput,
                on_focus: onFocus,
                r#type:"text",

            }
            // The Dropdown List
            // Only show if is_open is true and we have items to show
            if is_open() && !filtered_items.read().is_empty() {
                ul { class: ["absolute",
                            "z-10",
                            "w-full",
                            "mt-1",
                            "bg-white",
                            "border",
                            "border-gray-200",
                            "rounded-md",
                            "shadow-lg",
                            "max-h-60",
                            "overflow-y-auto",
                            ].join(" "),

                    for item in filtered_items.read().clone(){
                        li { class: ["px-4",
                                    "py-2",
                                    "hover:bg-blue-50",
                                    "cursor-pointer",
                                    "text-red-700",
                                    "transition-colors",
                                    "duration-150",
                                ].join(" "),
                            // Prevent default prevents the input from losing focus immediately
                            onmousedown: move |_|{
                                search_text.set(item.clone()); //update input to match selected item
                                props.on_select.call(item.clone()); // notify parent
                                is_open.set(false); //close menu
                            },
                            "{item}"
                        }
                    }
                }
            }
            // Optional "No results" state.
            else if is_open() && filtered_items.read().is_empty() {
                p { class: ["px-4",
                            "py-2",
                            "text-gray-700"
                            ].join(""),
                    "No results found"}
            }
        }
    }
}