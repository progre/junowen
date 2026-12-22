use junowen_lobby::Translator;
use rust_i18n::t;

pub struct TranslatorGateway;

impl Translator for TranslatorGateway {
    fn translate(&self, key: &str) -> String {
        t!(key).into_owned()
    }
}
