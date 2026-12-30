use super::models::{CulturalStyle, Dynasty, DynastyGroup, ThemeVariant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotifPattern {
    ImperialGrid,
    DiaperLozenge,
    FleurGrid,
    FabergeDiamond,
    JaliStar,
    CloudFret,
    SeigaihaWave,
    MeanderKey,
    LotusPapyrus,
    PersepolisRosette,
    MediciSpheres,
    IznikStar,
    RunicChevron,
    CrownLattice,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CardSilhouette {
    BaroqueFrame,
    PointedArch,
    CutCorner,
    ClassicalPediment,
    CartoucheCapsule,
    ModernClean,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CrestGlyph {
    DoubleEagle,
    TudorRose,
    FleurDeLis,
    FabergeCrown,
    ImperialCrown,
    TajArch,
    ImperialSeal,
    ShogunMon,
    RomanLaurel,
    WingedDisc,
    PersepolisSun,
    MediciPalle,
    OttomanCrescent,
    Thunderbolt,
    Vegvisir,
    HeritageShield,
}

#[derive(Debug, Clone, Copy)]
pub struct DynastyVisualProfile {
    pub style: CulturalStyle,
    pub label: &'static str,
    pub architectural_note: &'static str,
    pub motif: MotifPattern,
    pub card_shape: CardSilhouette,
    pub crest: CrestGlyph,
    pub canvas_bg_dark: u32,
    pub canvas_vig_dark: u32,
    pub panel_bg_dark: u32,
    pub card_bg_dark: u32,
    pub accent_dark: u32,
    pub gold_dark: u32,
    pub border_dark: u32,
    pub canvas_bg_light: u32,
    pub canvas_vig_light: u32,
    pub panel_bg_light: u32,
    pub card_bg_light: u32,
    pub accent_light: u32,
    pub gold_light: u32,
    pub border_light: u32,
    pub display_font: &'static str,
}

impl DynastyVisualProfile {
    pub fn canvas_bg(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.canvas_bg_dark, ThemeVariant::WarmParchment => self.canvas_bg_light }
    }
    pub fn canvas_vig(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.canvas_vig_dark, ThemeVariant::WarmParchment => self.canvas_vig_light }
    }
    pub fn panel_bg(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.panel_bg_dark, ThemeVariant::WarmParchment => self.panel_bg_light }
    }
    pub fn card_bg(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.card_bg_dark, ThemeVariant::WarmParchment => self.card_bg_light }
    }
    pub fn accent(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.accent_dark, ThemeVariant::WarmParchment => self.accent_light }
    }
    pub fn gold(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.gold_dark, ThemeVariant::WarmParchment => self.gold_light }
    }
    pub fn border(self, t: ThemeVariant) -> u32 {
        match t { ThemeVariant::DarkObsidian => self.border_dark, ThemeVariant::WarmParchment => self.border_light }
    }
    pub fn accent_hex(self, t: ThemeVariant) -> String {
        format!("#{:06X}", self.accent(t))
    }
}

pub const ALL_PROFILES: &[DynastyVisualProfile] = &[
    DynastyVisualProfile {
        style: CulturalStyle::HabsburgImperial, label: "Imperial Baroque",
        architectural_note: "Hofburg gilded symmetry & double-eagle heraldry",
        motif: MotifPattern::ImperialGrid, card_shape: CardSilhouette::BaroqueFrame, crest: CrestGlyph::DoubleEagle,
        canvas_bg_dark: 0x120D10, canvas_vig_dark: 0x080507, panel_bg_dark: 0x191216, card_bg_dark: 0x22181E,
        accent_dark: 0xD45464, gold_dark: 0xDFBB6B, border_dark: 0x3D2932,
        canvas_bg_light: 0xF6F0E6, canvas_vig_light: 0xE8DBCA, panel_bg_light: 0xFCF7EE, card_bg_light: 0xFFFDF9,
        accent_light: 0x8F2233, gold_light: 0x9B7020, border_light: 0xD9C7B0,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::TudorGothic, label: "Tudor Gothic",
        architectural_note: "Hampton Court rose diaperwork & heraldic lozenges",
        motif: MotifPattern::DiaperLozenge, card_shape: CardSilhouette::BaroqueFrame, crest: CrestGlyph::TudorRose,
        canvas_bg_dark: 0x120D13, canvas_vig_dark: 0x080509, panel_bg_dark: 0x19121B, card_bg_dark: 0x231926,
        accent_dark: 0xD35B8D, gold_dark: 0xDFBC6D, border_dark: 0x3E293D,
        canvas_bg_light: 0xF6EFE5, canvas_vig_light: 0xE6D8C7, panel_bg_light: 0xFCF6EE, card_bg_light: 0xFFFDF8,
        accent_light: 0x84204D, gold_light: 0x966D1F, border_light: 0xD7C4B4,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::BourbonVersailles, label: "Versailles Royal",
        architectural_note: "Bleu de roi panelling & gilded fleur-de-lis",
        motif: MotifPattern::FleurGrid, card_shape: CardSilhouette::BaroqueFrame, crest: CrestGlyph::FleurDeLis,
        canvas_bg_dark: 0x0B111C, canvas_vig_dark: 0x05080F, panel_bg_dark: 0x111929, card_bg_dark: 0x182339,
        accent_dark: 0x5B91DC, gold_dark: 0xE2C16F, border_dark: 0x293957,
        canvas_bg_light: 0xF2EFE7, canvas_vig_light: 0xE1DBC9, panel_bg_light: 0xF9F7F1, card_bg_light: 0xFFFEFA,
        accent_light: 0x1D4987, gold_light: 0x9C7322, border_light: 0xCEC6B2,
        display_font: "Palatino Linotype",
    },
    DynastyVisualProfile {
        style: CulturalStyle::RomanovFaberge, label: "Imperial Fabergé",
        architectural_note: "St. Petersburg guilloché enamel lattice & sapphire",
        motif: MotifPattern::FabergeDiamond, card_shape: CardSilhouette::BaroqueFrame, crest: CrestGlyph::FabergeCrown,
        canvas_bg_dark: 0x0A121B, canvas_vig_dark: 0x05090E, panel_bg_dark: 0x101B29, card_bg_dark: 0x172538,
        accent_dark: 0x619EEB, gold_dark: 0xE0BF74, border_dark: 0x263B54,
        canvas_bg_light: 0xEFF2F4, canvas_vig_light: 0xDCE2E6, panel_bg_light: 0xF8FAFB, card_bg_light: 0xFFFFFF,
        accent_light: 0x1F4F94, gold_light: 0x9B7424, border_light: 0xC4CFD6,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::BritishCrown, label: "Westminster Heritage",
        architectural_note: "Modern constitutional navy & coronation gold",
        motif: MotifPattern::CrownLattice, card_shape: CardSilhouette::ModernClean, crest: CrestGlyph::ImperialCrown,
        canvas_bg_dark: 0x0C101A, canvas_vig_dark: 0x06080E, panel_bg_dark: 0x121826, card_bg_dark: 0x1A2235,
        accent_dark: 0x7187DF, gold_dark: 0xDEC06E, border_dark: 0x2B3650,
        canvas_bg_light: 0xF2F0EC, canvas_vig_light: 0xE2DED6, panel_bg_light: 0xFAF9F6, card_bg_light: 0xFFFFFF,
        accent_light: 0x2B3D86, gold_light: 0x967122, border_light: 0xCFCAC0,
        display_font: "Georgia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::MughalPietra, label: "Mughal Pietra Dura",
        architectural_note: "Emerald jade, sandstone ivory & cusped jali starwork",
        motif: MotifPattern::JaliStar, card_shape: CardSilhouette::PointedArch, crest: CrestGlyph::TajArch,
        canvas_bg_dark: 0x081412, canvas_vig_dark: 0x040A09, panel_bg_dark: 0x0E1E1B, card_bg_dark: 0x142925,
        accent_dark: 0x42BC92, gold_dark: 0xE6BF65, border_dark: 0x21443D,
        canvas_bg_light: 0xF5EFE2, canvas_vig_light: 0xE6DAC1, panel_bg_light: 0xFBF6EC, card_bg_light: 0xFFFDF8,
        accent_light: 0x17664B, gold_light: 0xA4721E, border_light: 0xD4C6AA,
        display_font: "Palatino Linotype",
    },
    DynastyVisualProfile {
        style: CulturalStyle::MingForbidden, label: "Imperial Forbidden City",
        architectural_note: "Cinnabar lacquer, imperial yellow & huiwen fretwork",
        motif: MotifPattern::CloudFret, card_shape: CardSilhouette::CutCorner, crest: CrestGlyph::ImperialSeal,
        canvas_bg_dark: 0x160B0A, canvas_vig_dark: 0x0A0504, panel_bg_dark: 0x1F110F, card_bg_dark: 0x2A1714,
        accent_dark: 0xE86950, gold_dark: 0xEDCA63, border_dark: 0x492922,
        canvas_bg_light: 0xF7EFE3, canvas_vig_light: 0xE9D9C2, panel_bg_light: 0xFDF7ED, card_bg_light: 0xFFFDF9,
        accent_light: 0xA32A1A, gold_light: 0xA67617, border_light: 0xDEC7AC,
        display_font: "Sitka Display",
    },
    DynastyVisualProfile {
        style: CulturalStyle::TokugawaEdo, label: "Edo Indigo & Washi",
        architectural_note: "Ai-iro indigo, lacquer gold & seigaiha ocean waves",
        motif: MotifPattern::SeigaihaWave, card_shape: CardSilhouette::CutCorner, crest: CrestGlyph::ShogunMon,
        canvas_bg_dark: 0x0D0E18, canvas_vig_dark: 0x06070D, panel_bg_dark: 0x141524, card_bg_dark: 0x1C1E31,
        accent_dark: 0x9186E0, gold_dark: 0xDEC178, border_dark: 0x30324F,
        canvas_bg_light: 0xF3EFE8, canvas_vig_light: 0xE2DCD0, panel_bg_light: 0xFAF7F2, card_bg_light: 0xFFFEFA,
        accent_light: 0x43388A, gold_light: 0x98742D, border_light: 0xCCC4B4,
        display_font: "Sitka Display",
    },
    DynastyVisualProfile {
        style: CulturalStyle::RomanClassical, label: "Roman Porphyry",
        architectural_note: "Imperial Tyrian marble, pediment arches & laurel",
        motif: MotifPattern::MeanderKey, card_shape: CardSilhouette::ClassicalPediment, crest: CrestGlyph::RomanLaurel,
        canvas_bg_dark: 0x130C14, canvas_vig_dark: 0x090509, panel_bg_dark: 0x1B111C, card_bg_dark: 0x251827,
        accent_dark: 0xC372B8, gold_dark: 0xDFBD74, border_dark: 0x422A45,
        canvas_bg_light: 0xF5EFE6, canvas_vig_light: 0xE5DACB, panel_bg_light: 0xFBF7F0, card_bg_light: 0xFFFDF9,
        accent_light: 0x732C68, gold_light: 0x987126, border_light: 0xD5C8B5,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::EgyptianPtolemaic, label: "Alexandrian Lapis",
        architectural_note: "Nile lapis, sandstone gold & royal cartouche seals",
        motif: MotifPattern::LotusPapyrus, card_shape: CardSilhouette::CartoucheCapsule, crest: CrestGlyph::WingedDisc,
        canvas_bg_dark: 0x071317, canvas_vig_dark: 0x03090C, panel_bg_dark: 0x0C1C22, card_bg_dark: 0x12272F,
        accent_dark: 0x3BB4C7, gold_dark: 0xE8C367, border_dark: 0x1F424D,
        canvas_bg_light: 0xF5EDD8, canvas_vig_light: 0xE5D6B5, panel_bg_light: 0xFBF5E6, card_bg_light: 0xFFFCF3,
        accent_light: 0x116978, gold_light: 0xA17118, border_light: 0xD4C199,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::PersianPersepolis, label: "Persepolis Ochre",
        architectural_note: "Achaemenid bronze, lapis sky & rosette relief motifs",
        motif: MotifPattern::PersepolisRosette, card_shape: CardSilhouette::ClassicalPediment, crest: CrestGlyph::PersepolisSun,
        canvas_bg_dark: 0x141009, canvas_vig_dark: 0x0A0704, panel_bg_dark: 0x1D170E, card_bg_dark: 0x271F13,
        accent_dark: 0xE5AC48, gold_dark: 0xEAC878, border_dark: 0x483821,
        canvas_bg_light: 0xF6EEDF, canvas_vig_light: 0xE7D8BE, panel_bg_light: 0xFCF6EA, card_bg_light: 0xFFFDF6,
        accent_light: 0x8F5F10, gold_light: 0x9F7018, border_light: 0xD8C5A5,
        display_font: "Palatino Linotype",
    },
    DynastyVisualProfile {
        style: CulturalStyle::MediciRenaissance, label: "Florentine Renaissance",
        architectural_note: "Brunelleschi marble, terracotta & Medici palle spheres",
        motif: MotifPattern::MediciSpheres, card_shape: CardSilhouette::ModernClean, crest: CrestGlyph::MediciPalle,
        canvas_bg_dark: 0x140E0A, canvas_vig_dark: 0x090604, panel_bg_dark: 0x1D150F, card_bg_dark: 0x261C15,
        accent_dark: 0xDE8B4B, gold_dark: 0xE2BE72, border_dark: 0x463123,
        canvas_bg_light: 0xF6EFE5, canvas_vig_light: 0xE6D9C7, panel_bg_light: 0xFCF7F0, card_bg_light: 0xFFFDF9,
        accent_light: 0x964912, gold_light: 0x9A6E20, border_light: 0xD6C4AE,
        display_font: "Palatino Linotype",
    },
    DynastyVisualProfile {
        style: CulturalStyle::OttomanIznik, label: "Ottoman Iznik",
        architectural_note: "Topkapi turquoise, Seljuk 8-fold starwork & crescent",
        motif: MotifPattern::IznikStar, card_shape: CardSilhouette::PointedArch, crest: CrestGlyph::OttomanCrescent,
        canvas_bg_dark: 0x071415, canvas_vig_dark: 0x030A0B, panel_bg_dark: 0x0D1E20, card_bg_dark: 0x13292C,
        accent_dark: 0x33BDB6, gold_dark: 0xE4BF68, border_dark: 0x1F4447,
        canvas_bg_light: 0xF1F0E8, canvas_vig_light: 0xDFDDD0, panel_bg_light: 0xF9F8F3, card_bg_light: 0xFFFEFA,
        accent_light: 0x0E6965, gold_light: 0x9A721E, border_light: 0xC9C8B8,
        display_font: "Palatino Linotype",
    },
    DynastyVisualProfile {
        style: CulturalStyle::GreekOlympus, label: "Aegean Olympus",
        architectural_note: "Marble ivory, Aegean blue & Ionic meander borders",
        motif: MotifPattern::MeanderKey, card_shape: CardSilhouette::ClassicalPediment, crest: CrestGlyph::Thunderbolt,
        canvas_bg_dark: 0x09131B, canvas_vig_dark: 0x04090E, panel_bg_dark: 0x0F1C28, card_bg_dark: 0x152636,
        accent_dark: 0x52A8E0, gold_dark: 0xE6C775, border_dark: 0x243E54,
        canvas_bg_light: 0xF2F1EC, canvas_vig_light: 0xE0DED4, panel_bg_light: 0xFAF9F5, card_bg_light: 0xFFFFFF,
        accent_light: 0x1B5C8A, gold_light: 0x9B7623, border_light: 0xC9C6B8,
        display_font: "Constantia",
    },
    DynastyVisualProfile {
        style: CulturalStyle::NorseRunic, label: "Nordic Runic",
        architectural_note: "Fjord slate, frost silver & carved angular knotwork",
        motif: MotifPattern::RunicChevron, card_shape: CardSilhouette::CutCorner, crest: CrestGlyph::Vegvisir,
        canvas_bg_dark: 0x0A1215, canvas_vig_dark: 0x04080A, panel_bg_dark: 0x111C21, card_bg_dark: 0x18272E,
        accent_dark: 0x6FB5C9, gold_dark: 0xC9D4DA, border_dark: 0x283E47,
        canvas_bg_light: 0xEEF1F2, canvas_vig_light: 0xDBE1E3, panel_bg_light: 0xF7F9FA, card_bg_light: 0xFFFFFF,
        accent_light: 0x265E6E, gold_light: 0x5D6E78, border_light: 0xC0CCD1,
        display_font: "Bahnschrift",
    },
    DynastyVisualProfile {
        style: CulturalStyle::ModernHeritage, label: "Modern Archival",
        architectural_note: "Clean contemporary editorial lineage & gilded rules",
        motif: MotifPattern::ImperialGrid, card_shape: CardSilhouette::ModernClean, crest: CrestGlyph::HeritageShield,
        canvas_bg_dark: 0x0C1016, canvas_vig_dark: 0x06080C, panel_bg_dark: 0x131822, card_bg_dark: 0x1A2230,
        accent_dark: 0x6E9BE0, gold_dark: 0xD8B568, border_dark: 0x2A3548,
        canvas_bg_light: 0xF4EFE6, canvas_vig_light: 0xE4DCCA, panel_bg_light: 0xFAF6EE, card_bg_light: 0xFFFDF9,
        accent_light: 0x2E548E, gold_light: 0x987122, border_light: 0xD3C8B3,
        display_font: "Palatino Linotype",
    },
];

pub fn get_profile(style: CulturalStyle) -> DynastyVisualProfile {
    ALL_PROFILES.iter().copied().find(|p| p.style == style).unwrap_or(ALL_PROFILES[15])
}

pub fn for_dynasty(dynasty: &Dynasty) -> DynastyVisualProfile {
    if let Some(style) = dynasty.visual_style {
        return get_profile(style);
    }
    let style = match dynasty.id.to_lowercase().as_str() {
        "habsburg" => CulturalStyle::HabsburgImperial,
        "tudor" => CulturalStyle::TudorGothic,
        "bourbon" => CulturalStyle::BourbonVersailles,
        "romanov" => CulturalStyle::RomanovFaberge,
        "british" => CulturalStyle::BritishCrown,
        "mughal" => CulturalStyle::MughalPietra,
        "ming" => CulturalStyle::MingForbidden,
        "tokugawa" => CulturalStyle::TokugawaEdo,
        "julio-claudian" => CulturalStyle::RomanClassical,
        "ptolemaic" => CulturalStyle::EgyptianPtolemaic,
        "achaemenid" => CulturalStyle::PersianPersepolis,
        "medici" => CulturalStyle::MediciRenaissance,
        "ottoman" => CulturalStyle::OttomanIznik,
        "greek-olympians" => CulturalStyle::GreekOlympus,
        "norse-aesir" => CulturalStyle::NorseRunic,
        _ => detect_style(&dynasty.name, &format!("{} {}", dynasty.region, dynasty.summary), dynasty.group),
    };
    get_profile(style)
}

pub fn detect_style(name: &str, context: &str, group: DynastyGroup) -> CulturalStyle {
    let text = format!("{name} {context}").to_lowercase();
    let has = |terms: &[&str]| terms.iter().any(|t| text.contains(t));

    if has(&["mughal", "chola", "gupta", "maurya", "maratha", "rajput", "india", "delhi", "vijayanagara", "pallava", "deccan", "bengal", "sikh", "pala"]) {
        return CulturalStyle::MughalPietra;
    }
    if has(&["qing", "ming", "han", "tang", "song", "yuan", "zhou", "shang", "china", "chinese", "forbidden"]) {
        return CulturalStyle::MingForbidden;
    }
    if has(&["japan", "shogun", "tokugawa", "fujiwara", "minamoto", "yamato", "oda", "toyotomi", "joseon", "korea", "goryeo", "silla", "edo", "kyoto"]) {
        return CulturalStyle::TokugawaEdo;
    }
    if has(&["egypt", "pharaoh", "ptolem", "ramess", "nile", "cleopatra", "amun", "memphis"]) {
        return CulturalStyle::EgyptianPtolemaic;
    }
    if has(&["persia", "iran", "achaemen", "sassan", "safavid", "parthi", "pahlavi", "cyrus", "darius", "babylon", "assyria", "sumer"]) {
        return CulturalStyle::PersianPersepolis;
    }
    if has(&["ottoman", "osman", "abbasid", "umayyad", "mamluk", "seljuk", "timurid", "caliph", "turk", "arab", "fatimid", "ayyubid", "saud", "hashem"]) {
        return CulturalStyle::OttomanIznik;
    }
    if has(&["roman", "rome", "julio", "flavian", "severan", "constantin", "byzant", "palaiolog", "komnen", "caesar", "emperor"]) {
        return CulturalStyle::RomanClassical;
    }
    if has(&["greek", "olymp", "athen", "sparta", "macedon", "seleucid", "antigon", "myth"]) {
        return CulturalStyle::GreekOlympus;
    }
    if has(&["norse", "viking", "aesir", "asgard", "nordic", "scandinav", "rune", "odin", "thor", "swed", "norweg", "danish", "oldenburg"]) {
        return CulturalStyle::NorseRunic;
    }
    if has(&["medici", "borgia", "sforza", "este", "visconti", "savoy", "florence", "venice", "italy", "italian", "renaissance", "pope"]) {
        return CulturalStyle::MediciRenaissance;
    }
    if has(&["tudor", "plantagenet", "york", "lancaster", "stuart", "england", "english", "scott", "wales", "norman", "angevin", "wessex"]) {
        return CulturalStyle::TudorGothic;
    }
    if has(&["bourbon", "valois", "capet", "caroling", "meroving", "orleans", "bonaparte", "france", "french", "versailles"]) {
        return CulturalStyle::BourbonVersailles;
    }
    if has(&["romanov", "rurik", "russia", "russian", "tsar", "kiev", "muscov"]) {
        return CulturalStyle::RomanovFaberge;
    }
    if has(&["habsburg", "hohenzollern", "wittelsbach", "austria", "german", "prussia", "holy roman", "spain", "spanish", "castile", "aragon", "burgund"]) {
        return CulturalStyle::HabsburgImperial;
    }
    if has(&["windsor", "hanover", "british", "united kingdom", "commonwealth"]) {
        return CulturalStyle::BritishCrown;
    }
    match group {
        DynastyGroup::Asia => CulturalStyle::MingForbidden,
        DynastyGroup::Ancient => CulturalStyle::RomanClassical,
        DynastyGroup::Power => CulturalStyle::MediciRenaissance,
        DynastyGroup::Mythology => CulturalStyle::GreekOlympus,
        DynastyGroup::Europe => CulturalStyle::ModernHeritage,
    }
}
