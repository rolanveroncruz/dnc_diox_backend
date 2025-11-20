use dioxus::prelude::*;
use crate::CSS;
#[component]
pub fn Login() -> Element {
    rsx! {
            div { class: "bg-white rounded-2xl shadow-2xl max-w-xl p-8!",

                // This div is the top portion of the login box.
                div { class: "text-center mb-8",
                    // This next div is the graphic of a person's shadow.
                    div { class: "inline-block p-3 bg-indigo-100 rounded-full mb-4",
                        svg {
                            class: "w-12 h-12 text-indigo-600",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                d: "M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z",
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                            }
                        }
                    }
                    h2 { class: "text-3xl m-4! font-bold text-gray-500 ", "Welcome To"}
                    h1 { class: "text-6xl m-4! font-bold text-gray-800 ", "DNC's Digital System" }
                    p { class: "text-gray-500 mt-2! mb-4!", "Please sign in to your account" }
                }
                // End of top portion of login box

                div { class: "space-y-10!",
                    div {
                        label {
                            class: "block text-sm font-medium text-gray-700 mb-4",
                            r#for: "username",
                            "\n                    Username\n                "
                        }
                        input {
                            class: "w-full px-4 py-3 border! border-gray-300! rounded-lg focus:ring-2 focus:ring-indigo-500 focus:border-transparent transition duration-200 outline-none",
                            id: "username",
                            placeholder: "Enter your email address",
                            r#type: "text",
                        }
                    }
                    div {
                        label {
                            class: "block text-sm font-medium text-gray-700 mb-2",
                            r#for: "password",
                            "\n                    Password\n                "
                        }
                        input {
                            class: "w-full px-4 py-3 border! border-gray-300! rounded-lg focus:ring-2 focus:ring-indigo-500 focus:border-transparent transition duration-200 outline-none",
                            id: "password",
                            placeholder: "Enter your password",
                            r#type: "password",
                        }
                    }
                    div { class: "flex items-center justify-between",
                        label { class: "flex items-center",
                            input {
                                class: "w-4 h-4 text-indigo-600 border-gray-300 rounded focus:ring-indigo-500",
                                r#type: "checkbox",
                            }
                            span { class: "ml-2 text-sm text-gray-600", "Remember me" }
                        }
                        a {
                            class: "text-sm text-indigo-600 hover:text-indigo-800 transition duration-200",
                            href: "#",
                            "\n                    Forgot password?\n                "
                        }
                    }
                    button {
                        class: "w-full! bg-indigo-600! text-white! py-3! rounded-lg! font-semibold hover:bg-indigo-700! focus:ring-4 focus:ring-indigo-300 transition duration-200 transform hover:scale-[1.02] active:scale-[0.98]",
                        "onclick": "handleLogin()",
                        "\n                Sign In\n            "
                    }
                }

            }
    }
}

