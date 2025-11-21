use dioxus::prelude::*;

#[derive(Props, PartialEq, Clone)]
pub struct FloatingLabelInputProps {
    /// The unique ID for the input, needed for the label's `html_for`.
    id: String,
    /// The text for the floating label.
    label: String,
    /// The input's current value (controlled component pattern).
    value: String,
    /// A callback fired when the input value changes.
    #[props(optional)]
    on_input: EventHandler<FormEvent>,
    /// The input's type (e.g., "text", "email", "password").
    #[props(default = "text".to_string())]
    r#type: String,
    /// Callback fired when the input loses focus.
    #[props(default)]
    on_blur: EventHandler<FocusEvent>,
    #[props(default)]
    on_focus: EventHandler<FocusEvent>,
}

#[component]
pub fn Textfield(props: FloatingLabelInputProps) -> Element {
    let mut input_text = use_signal(|| String::new());
    let input_id = props.id.clone();
    let label_txt = props.label.clone();
    let input_type = props.r#type.clone();

    // Key to the floating label effect: The <input> element must be the *immediate*
    // preceding sibling of the <label> element and must have the 'peer' class.
    rsx! {
        // 1. Relative container for absolute positioning of the label.
        div { class:"relative",
            // 2. The actual input element.
            input {
                id:"{input_id}",
                r#type:"{input_type}",
                value:"{props.value}",
                oninput: move |evt| {
                    input_text.set(evt.value());
                    props.on_input.call(evt);
                },
                // IMPORTANT: The placeholder must be non-empty (e.g., a single space)
                // for peer-placeholder-shown to work correctly when the input is empty.
                placeholder:" ",
                class:["peer",
                    "block w-full",
                    "px-2.5",
                    "py-4",
                    "text-base",
                    "text-gray-900",
                    "bg-white!",
                    "border!",
                    "border-gray-900",
                    "rounded-lg!",
                    "appearance-none",
                    "focus:outline-none",
                    "focus:ring-0",
                    "focus:border-blue-600!",
                    ].join(" "),
                onblur: move |evt| props.on_blur.call(evt),
                onfocus: move |evt| props.on_focus.call(evt),
            }

            // 3. Floating label.
            label {
                r#for: "{input_id}",
                class: ["absolute", // This puts the label in a position relative to the parent div.
                        "left-2.5",
                        "z-10",
                        "origin-[0]",
                        "text-base",
                        "text-gray-500",
                        "duration-300",
                        "transform",
                        "pointer-events-none",
                        // ==============================
                        // 1. FLOATED STATE (Base and Focus)
                        "-translate-y-4", // Base (floated) state of label
                        "scale-75",
                        "top-1",
                        "px-1",
                        "text-blue-600",
                        "bg-white",
                        // ======================
                        // 2. STARTING STATE (Placeholder shown/Inside)
                        // When placeholder is shown. (The "Inside" State)
                        //(input is empty and unfocused/focused)
                        // ======================
                        "peer-placeholder-shown:scale-75",
                        "peer-placeholder-shown:top-0",
                        "peer-placeholder-shown:translate-y-0",
                        //============================
                        // 3. FOCUS STATE
                        // Position matches base state.
                        "peer-focus:scale-75",
                        "peer-focus:-translate-y-4",
                        "peer-focus:-top-1",
                        "peer-focus:bg-white",
                        ].join(" "),
                // The label text
                "{label_txt}"
            }
        }
    }
}
