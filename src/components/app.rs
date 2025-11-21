use dioxus::prelude::*;

use crate::CSS;
use crate::components::login::Login;
use crate::components::test::Test;
#[component]
pub fn App() -> Element {
    rsx! {
        Stylesheet{href:CSS}
        div{ class: "dnc-bg flex flex-row items-center justify-center min-h-screen p-12",
            div{ id:"login_div",
                    Login{}
                }
            div{ id: "test_div",
                    Test{}
                }
        }
    }
}
