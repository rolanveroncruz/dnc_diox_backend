use std::string::ToString;
use dioxus::prelude::*;
use crate::components::autocomplete::Autocomplete;
use crate::components::text_field::Textfield;


#[component]
pub fn Test()-> Element{
    let FRUITS = vec![
        "Apple".to_string(), "Apricot".to_string(),
        "Banana".to_string(), "Blackberry".to_string(), "Blueberry".to_string(),
        "Cherry".to_string(), "Cranberry".to_string(), "Date".to_string(), "Dragonfruit".to_string(),
        "Elderberry".to_string(), "Fig".to_string(), "Grape".to_string(), "Guava".to_string(),
        "Honeydew".to_string(), "Kiwi".to_string()];

    let mut name = use_signal(|| String::from(""));
    rsx!{
        div {
            class: ["p-8",
                "max-w-sm",
                "mx-auto",
                "flex-row"
            ].join(" "),

            div{id:"text_field_div",
                class:["p-8",
                ].join(" "),

                Textfield {
                    id:"user_name_input".to_string(),
                    label:"Name".to_string(),
                    value:name.to_string(),
                    on_input: move |evt:FormEvent|{
                        name.set(evt.value().clone());
                    },
                }
                p {
                    class: ["mt-4",
                        "text-sm",
                        "text-gray-600",
                        "mb-4",
                    ].join(" "),
                    "Current Value: {name}"
                }
            }
            div{ id:"autocomplete_div",
                Autocomplete{
                    id:"fruit_autocomplete".to_string(),
                    label:"Fruit".to_string(),
                    items: FRUITS,
                    on_select: move |s| info!("Selected fruit {}", s),
                }
        }

        }
    }
}