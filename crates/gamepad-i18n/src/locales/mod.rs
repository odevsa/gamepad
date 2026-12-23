//! One module per language; each `translate` is an exhaustive match (FR-006-04).

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod nl;
mod pl;
mod pt_br;
mod ru;
mod tr;
mod zh;
mod zh_tw;

use crate::{Language, TextKey};

pub(crate) fn translate(language: Language, key: TextKey) -> &'static str {
    match language {
        Language::En => en::translate(key),
        Language::Es => es::translate(key),
        Language::PtBr => pt_br::translate(key),
        Language::De => de::translate(key),
        Language::Fr => fr::translate(key),
        Language::It => it::translate(key),
        Language::Ja => ja::translate(key),
        Language::Ko => ko::translate(key),
        Language::Nl => nl::translate(key),
        Language::Pl => pl::translate(key),
        Language::Ru => ru::translate(key),
        Language::Tr => tr::translate(key),
        Language::Zh => zh::translate(key),
        Language::ZhTw => zh_tw::translate(key),
    }
}
