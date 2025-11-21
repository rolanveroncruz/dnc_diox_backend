use dioxus::prelude::*;
use crate::components::text_field::Textfield;
#[component]
pub fn Test()-> Element{
    let mut name = use_signal(|| String::from(""));
    rsx!{
        div {
            class: ["p-8",
                "max-w-sm",
                "mx-auto",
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
                    "text-gray-600"
                ].join(" "),
                "Current Value: {name}"
            }
        }
    }
}