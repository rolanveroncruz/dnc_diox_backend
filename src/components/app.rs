use dioxus::prelude::*;

use crate::CSS;
use crate::components::login::Login;
#[component]
pub fn App() -> Element {
    rsx! {
        Stylesheet{href:CSS}
        body{ class: "dnc-bg flex place-items-center justify-center min-h-screen p-12",
            Login{}
        }
    }
}
