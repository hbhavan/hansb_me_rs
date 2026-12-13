use dioxus::prelude::*;

#[derive(Clone, PartialEq)]
#[allow(dead_code)]
pub enum PrgLanguage {
    CSharp,
    Haskell,
    Rust,
    Typescript,
}

impl PrgLanguage {
    pub fn to_string(&self) -> &str {
        use PrgLanguage::*;
        match self {
            CSharp => "C#",
            Haskell => "Haskell",
            Rust => "Rust",
            Typescript => "Typescript",
        }
    }
}

#[component]
pub fn CodeBlock(code: String, lang: String) -> Element {
    let mut text = use_signal(|| code.clone());
    let l = lang.clone();

    use_effect(use_reactive!(|(code, lang)| {
        spawn(async move {
            info!("Running hljs");
            let mut hl_js = document::eval(r#"
                const [code, lang] = await dioxus.recv();
                // wait for the CDN script to finish loading
                while (!window.hljs) {
                    await new Promise(r => setTimeout(r, 50));
                }
                const out = hljs.highlight(code, { language: lang, ignoreIllegals: true });
                dioxus.send(out.value);"#);

            hl_js.send((code, lang)).unwrap();

            match hl_js.recv::<String>().await {
                Ok(c) => text.set(c),
                Err(e) => info!("{}", e)
            }
        });
    }));

    rsx! {
        pre { class: "code-block hljs language-{l}",
            code { dangerous_inner_html: {text} }
        }
    }
}
