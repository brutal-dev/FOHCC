//! Idiomas do app: paridade com o programa original (10 línguas).
//!
//! A tradução é chave→texto: as chaves são as próprias strings pt-BR usadas
//! na UI; `tr()` devolve a tradução do idioma ativo, caindo na própria chave
//! (pt) quando não existir — assim uma string nova nunca "quebra" e a
//! cobertura pode crescer incrementalmente. Cada idioma vive em um módulo
//! próprio (`en.rs`, `de.rs`, …).

use serde::{Deserialize, Serialize};

mod de;
mod en;
mod es;
mod fr;
mod it;
mod ja;
mod ko;
mod zhcn;
mod zhtw;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    Pt,
    En,
    De,
    Es,
    Fr,
    It,
    Ja,
    Ko,
    ZhCn,
    ZhTw,
}

impl Lang {
    /// Todos os idiomas, na ordem do seletor.
    pub const ALL: [Lang; 10] = [
        Lang::Pt,
        Lang::En,
        Lang::De,
        Lang::Es,
        Lang::Fr,
        Lang::It,
        Lang::Ja,
        Lang::Ko,
        Lang::ZhCn,
        Lang::ZhTw,
    ];

    /// Nome do idioma no próprio idioma (o seletor não traduz nomes).
    pub fn native_name(self) -> &'static str {
        match self {
            Lang::Pt => "Português",
            Lang::En => "English",
            Lang::De => "Deutsch",
            Lang::Es => "Español",
            Lang::Fr => "Français",
            Lang::It => "Italiano",
            Lang::Ja => "日本語",
            Lang::Ko => "한국어",
            Lang::ZhCn => "简体中文",
            Lang::ZhTw => "繁體中文",
        }
    }

    /// Índice estável do idioma (comunicação entre threads — ex.: menu do
    /// tray nativo, que precisa do idioma corrente fora da thread da UI).
    pub fn to_index(self) -> usize {
        Lang::ALL.iter().position(|l| *l == self).unwrap_or(0)
    }

    /// Inverso de [`Lang::to_index`].
    pub fn from_index(i: usize) -> Lang {
        Lang::ALL[i.min(Lang::ALL.len() - 1)]
    }
}

/// Traduz `key` (pt-BR) para o idioma ativo.
pub fn tr(lang: Lang, key: &'static str) -> &'static str {
    match lang {
        Lang::Pt => key,
        Lang::En => en::tr(key),
        Lang::De => de::tr(key),
        Lang::Es => es::tr(key),
        Lang::Fr => fr::tr(key),
        Lang::It => it::tr(key),
        Lang::Ja => ja::tr(key),
        Lang::Ko => ko::tr(key),
        Lang::ZhCn => zhcn::tr(key),
        Lang::ZhTw => zhtw::tr(key),
    }
}