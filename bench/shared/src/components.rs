// Icon sizes in CSS pixels.
pub const ICON_HERO: u32 = 96;
pub const ICON_CARD: u32 = 56;
pub const ICON_ROW: u32 = 40;
pub const ICON_LOGO: u32 = 24;
pub const ICON_INLINE: u32 = 16;

// The text field and the submit button of a small form.
pub const FIELD: &str = "h-[30px] min-w-0 flex-1 border border-line-strong bg-bg px-2 font-mono text-xs \
     text-ink-strong placeholder:text-ink-muted focus:border-accent focus:outline-none";
pub const SUBMIT: &str = "h-[30px] border border-accent px-3 font-mono text-xs font-medium text-accent \
     hover:bg-accent hover:text-bg";

// Links in filters and pagers. CHIP is combined with CHIP_CHOSEN for the
// current choice, and with CHIP_CHOICE for the others.
pub const CHIP: &str = "border px-2 py-0.5 font-mono text-xs font-medium";
pub const CHIP_CHOSEN: &str = "border-accent bg-accent text-bg";
pub const CHIP_CHOICE: &str = "border-line-strong text-ink hover:border-accent hover:text-accent";

// Section headings and column labels.
pub const LABEL: &str =
    "font-mono text-[11px] font-medium uppercase tracking-[.06em] text-ink-muted";
pub const HEADING: &str =
    "font-mono text-xs font-semibold uppercase tracking-[.08em] text-ink-strong";
// Small mono tags such as SOLO or FINAL BLOW.
pub const TAG: &str = "font-mono text-[10px] font-semibold uppercase tracking-[.06em]";

/// Which image of a type to request.
#[derive(Clone, Copy, PartialEq)]
pub enum TypeArt {
    Icon,
    Bp,
    Bpc,
    Relic,
    /// A 3D render, which only exists for things that can be in space.
    Render,
}

#[derive(Clone, Copy, PartialEq)]
pub enum IconKind {
    Character,
    Corporation,
    Alliance,
    Type,
}

/// Artwork for an entity, served through our own image routes.
#[derive(Clone, Copy)]
pub struct Icon {
    pub kind: IconKind,
    pub id: u64,
    pub art: TypeArt,
}

impl Icon {
    pub fn character(id: u64) -> Self {
        Icon {
            kind: IconKind::Character,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn corporation(id: u64) -> Self {
        Icon {
            kind: IconKind::Corporation,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn alliance(id: u64) -> Self {
        Icon {
            kind: IconKind::Alliance,
            id,
            art: TypeArt::Icon,
        }
    }

    pub fn of_type(id: u64) -> Self {
        Icon::art(id, TypeArt::Icon)
    }

    pub fn art(id: u64, art: TypeArt) -> Self {
        Icon {
            kind: IconKind::Type,
            id,
            art,
        }
    }

    /// Returns the URL of the image to show at `px` CSS pixels, which is the
    /// smallest size that is at least 2x, or the largest one there is.
    pub fn src(&self, px: u32) -> Src {
        let flat = self.kind == IconKind::Type && self.art != TypeArt::Render;
        let largest = if flat { 64 } else { 1024 };
        let size = [32, 64, 128, 256, 512, 1024]
            .into_iter()
            .find(|size| px * 2 <= *size && *size <= largest)
            .unwrap_or(largest);
        let kind = match self.kind {
            IconKind::Character => "characters",
            IconKind::Corporation => "corporations",
            IconKind::Alliance => "alliances",
            IconKind::Type => "types",
        };
        let variation = match self.art {
            TypeArt::Icon => "",
            TypeArt::Bp => "&variation=bp",
            TypeArt::Bpc => "&variation=bpc",
            TypeArt::Relic => "&variation=relic",
            TypeArt::Render => "&variation=render",
        };
        Src {
            kind,
            id: self.id,
            size,
            variation,
        }
    }
}

/// The parts of the URL of an image, which [`Icon::src`] returns.
pub struct Src {
    pub kind: &'static str,
    pub id: u64,
    pub size: u32,
    pub variation: &'static str,
}

/// Whether an entity can lose ships. Systems and regions can't, so they
/// have no losses or efficiency to show.
#[derive(Clone, Copy, PartialEq)]
pub enum Sides {
    Both,
    KillsOnly,
}

#[derive(Clone, Copy)]
pub struct Totals {
    pub ships_destroyed: u64,
    pub ships_lost: u64,
    pub isk_destroyed: f64,
    pub isk_lost: f64,
}

impl Totals {
    pub fn efficiency(&self) -> Option<f64> {
        let total = self.isk_destroyed + self.isk_lost;
        (total > 0.0).then(|| self.isk_destroyed / total)
    }
}

pub struct EntityStats {
    pub all_time: Totals,
    pub days_90: Totals,
    pub days_7: Totals,
}
