use dioxus::prelude::*;
use crate::CSS;
#[component]
pub fn Test()-> Element{
    rsx!{
        Stylesheet{href:CSS}

        h2{class:"text-4xl font-bold underline text-red-500 p-8! m-4!", "Welcome!"}
        h1{class:"text-5xl font-bold underline text-blue-500 p-8! m-8!",
            "Hello World"
        }


    }


}