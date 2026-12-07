use serde::{Deserialize, Serialize};

/// Maximum intoxication gauge before a drinker loses consciousness and forfeits.
pub const MAX_INTOXICATION: i32 = 12;
/// Intoxication threshold (>= 90% of 12) where consuming Spiritum causes Ending 7.
pub const CRITICAL_INTOXICATION_THRESHOLD: i32 = 11;
/// Maximum Soul Stability pips before consecutive Ice-Shard Shocks cause Void Blackout.
pub const MAX_SOUL_STABILITY: i32 = 3;

/// Types of infernal and soothing beverages served on the Pandemonium bar tray.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum DrinkKind {
    GhostWater,
    MirageTonic,
    AmberBitter,
    CinderRye,
    BrimstoneAbsinthe,
    Spiritum,
}

impl DrinkKind {
    /// Display name of the drink.
    pub fn name(self) -> &'static str {
        match self {
            DrinkKind::GhostWater => "Ghost Water",
            DrinkKind::MirageTonic => "Mirage Tonic",
            DrinkKind::AmberBitter => "Amber Bitter",
            DrinkKind::CinderRye => "Cinder Rye",
            DrinkKind::BrimstoneAbsinthe => "Brimstone Absinthe",
            DrinkKind::Spiritum => "Spiritum (196-Proof)",
        }
    }

    /// Short compact label for tray preview chips and badges.
    pub fn short_label(self) -> &'static str {
        match self {
            DrinkKind::GhostWater => "Water (+0/+1c)",
            DrinkKind::MirageTonic => "Tonic (-1)",
            DrinkKind::AmberBitter => "Bitter (+1)",
            DrinkKind::CinderRye => "Rye (+2)",
            DrinkKind::BrimstoneAbsinthe => "Absinthe (+3)",
            DrinkKind::Spiritum => "Spiritum (+5)",
        }
    }

    /// Base intoxication delta before active Rule Breakdown modifiers.
    pub fn base_intoxication(self) -> i32 {
        match self {
            DrinkKind::GhostWater => 0,
            DrinkKind::MirageTonic => -1,
            DrinkKind::AmberBitter => 1,
            DrinkKind::CinderRye => 2,
            DrinkKind::BrimstoneAbsinthe => 3,
            DrinkKind::Spiritum => 5,
        }
    }

    /// Returns the diluted tier used by the `DilutePour` trick card.
    pub fn diluted(self) -> Self {
        match self {
            DrinkKind::Spiritum => DrinkKind::CinderRye,
            DrinkKind::BrimstoneAbsinthe => DrinkKind::AmberBitter,
            DrinkKind::CinderRye => DrinkKind::AmberBitter,
            DrinkKind::AmberBitter => DrinkKind::GhostWater,
            DrinkKind::GhostWater | DrinkKind::MirageTonic => DrinkKind::MirageTonic,
        }
    }

    /// Returns the spiked tier used by Lady Vesper's `HousePour` deception.
    pub fn spiked(self) -> Self {
        match self {
            DrinkKind::MirageTonic => DrinkKind::GhostWater,
            DrinkKind::GhostWater => DrinkKind::AmberBitter,
            DrinkKind::AmberBitter => DrinkKind::CinderRye,
            DrinkKind::CinderRye => DrinkKind::BrimstoneAbsinthe,
            DrinkKind::BrimstoneAbsinthe | DrinkKind::Spiritum => DrinkKind::Spiritum,
        }
    }
}

/// A single shot glass on the bar counter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShotGlass {
    pub id: usize,
    pub drink: DrinkKind,
    pub consumed: bool,
    pub revealed_to_player: bool,
    pub known_to_warden: bool,
    pub injected_by_player: bool,
    pub swapped_onto_warden: bool,
    pub diluted: bool,
}

impl ShotGlass {
    /// Creates an unconsumed, hidden shot glass with the given drink.
    pub fn new(id: usize, drink: DrinkKind) -> Self {
        Self {
            id,
            drink,
            consumed: false,
            revealed_to_player: false,
            known_to_warden: false,
            injected_by_player: false,
            swapped_onto_warden: false,
            diluted: false,
        }
    }
}

/// Tactical Trick Cards played using Skull Coins earned during the match.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TrickCard {
    GlassPeek,
    SleightSwap,
    SpiritumInject,
    DilutePour,
    PassTheTray,
    PalateCleanser,
}

impl TrickCard {
    /// Ordered list of all 6 cards shown in the player's bottom fan.
    pub const ALL: [TrickCard; 6] = [
        TrickCard::GlassPeek,
        TrickCard::SleightSwap,
        TrickCard::SpiritumInject,
        TrickCard::DilutePour,
        TrickCard::PassTheTray,
        TrickCard::PalateCleanser,
    ];

    /// Card title.
    pub fn name(self) -> &'static str {
        match self {
            TrickCard::GlassPeek => "Glass Peek",
            TrickCard::SleightSwap => "Sleight Swap",
            TrickCard::SpiritumInject => "Spiritum Inject",
            TrickCard::DilutePour => "Dilute Pour",
            TrickCard::PassTheTray => "Pass the Tray",
            TrickCard::PalateCleanser => "Palate Cleanser",
        }
    }

    /// Base Skull Coin cost before `TripleTab` or `TaxedTricks`.
    pub fn base_cost(self) -> i32 {
        match self {
            TrickCard::GlassPeek => 1,
            TrickCard::SleightSwap => 2,
            TrickCard::SpiritumInject => 3,
            TrickCard::DilutePour => 2,
            TrickCard::PassTheTray => 2,
            TrickCard::PalateCleanser => 3,
        }
    }

    /// Whether the card requires targeting an unconsumed glass on the bar counter.
    pub fn needs_target_glass(self) -> bool {
        matches!(
            self,
            TrickCard::GlassPeek
                | TrickCard::SleightSwap
                | TrickCard::SpiritumInject
                | TrickCard::DilutePour
        )
    }

    /// Concise rules text for the card UI and tooltip.
    pub fn description(self) -> &'static str {
        match self {
            TrickCard::GlassPeek => "Reveal one mystery glass.",
            TrickCard::SleightSwap => "Mark a glass: Vesper must drink it.",
            TrickCard::SpiritumInject => "Turn one glass into Spiritum (+5).",
            TrickCard::DilutePour => "Halve one glass's proof.",
            TrickCard::PassTheTray => "Force Vesper to drink first.",
            TrickCard::PalateCleanser => "Safely purge -2 Intox (2r CD).",
        }
    }
}

/// Dynamic Rule Breakdowns that warp the match as intoxication rises.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum RuleBreakdown {
    None,
    TripleTab,
    InvertedPour,
    DoubleShot,
    BlindTray,
    HeavyPour,
    TaxedTricks,
}

impl RuleBreakdown {
    /// Display title for the top rule banner.
    pub fn name(self) -> &'static str {
        match self {
            RuleBreakdown::None => "Standard House Rules",
            RuleBreakdown::TripleTab => "TRIPLE TAB",
            RuleBreakdown::InvertedPour => "INVERTED POUR",
            RuleBreakdown::DoubleShot => "DOUBLE SHOT",
            RuleBreakdown::BlindTray => "BLIND TRAY",
            RuleBreakdown::HeavyPour => "HEAVY POUR",
            RuleBreakdown::TaxedTricks => "TAXED TRICKS",
        }
    }

    /// Concise rule explanation shown beneath the banner.
    pub fn summary(self) -> &'static str {
        match self {
            RuleBreakdown::None => "Pick one glass; Lady Vesper takes another.",
            RuleBreakdown::TripleTab => "All Skull Coin gains AND Trick Card costs are 3x!",
            RuleBreakdown::InvertedPour => "Water/Bitter act as +3; Absinthe/Spiritum act as +1.",
            RuleBreakdown::DoubleShot => "Both drinkers consume 2 glasses this round.",
            RuleBreakdown::BlindTray => "One glass is hidden from the tray preview.",
            RuleBreakdown::HeavyPour => "All positive-proof pours inflict +1 extra Intoxication.",
            RuleBreakdown::TaxedTricks => "Each Trick Card after your first costs +1 extra coin.",
        }
    }
}

/// Asymmetric house tricks played by Lady Vesper at the start of rounds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WardenDeception {
    None,
    VelvetSwap,
    HousePour,
    IronStomach,
    TripleTabOrder,
    FalseTell,
}

impl WardenDeception {
    /// Display name for the corner announcement badge.
    pub fn name(self) -> &'static str {
        match self {
            WardenDeception::None => "No Active Deception",
            WardenDeception::VelvetSwap => "Velvet Swap",
            WardenDeception::HousePour => "House Pour",
            WardenDeception::IronStomach => "Iron Stomach",
            WardenDeception::TripleTabOrder => "Triple Tab Order",
            WardenDeception::FalseTell => "False Tell",
        }
    }

    /// Player-facing explanation of the deception.
    pub fn summary(self) -> &'static str {
        match self {
            WardenDeception::None => "Lady Vesper plays straight this round.",
            WardenDeception::VelvetSwap => "She shuffled the tray behind her fan.",
            WardenDeception::HousePour => "She spiked one unrevealed glass by +1 tier.",
            WardenDeception::IronStomach => "Her next drink inflicts half Intoxication.",
            WardenDeception::TripleTabOrder => "She called a Triple Tab on the bar!",
            WardenDeception::FalseTell => "She masked her expression and concealed a tell.",
        }
    }
}

/// Lady Vesper's current emotional / physical state for sprite and dialogue rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum WardenMood {
    Smug,
    Intrigued,
    Tipsy,
    Rattled,
    Shocked,
    Defeated,
}

/// Current interactive phase of a match.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    PlayerTurn,
    SelectingGlassForCard(TrickCard),
    RoundInterlude,
    GameOver(EndingKind),
}

/// All 7 endings achievable in Reflux Roulette.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EndingKind {
    DawnAtTheDoor,
    IronConstitution,
    HighRollersTriumph,
    LastCall,
    MutualCollapse,
    VoidBlackout,
    SovereignsCocktail,
}

impl EndingKind {
    /// Ordered list of all 7 endings for the Endings Ledger gallery.
    pub const ALL: [EndingKind; 7] = [
        EndingKind::DawnAtTheDoor,
        EndingKind::IronConstitution,
        EndingKind::HighRollersTriumph,
        EndingKind::LastCall,
        EndingKind::MutualCollapse,
        EndingKind::VoidBlackout,
        EndingKind::SovereignsCocktail,
    ];

    /// Whether the ending counts as a victory for the player.
    pub fn is_victory(self) -> bool {
        matches!(
            self,
            EndingKind::DawnAtTheDoor
                | EndingKind::IronConstitution
                | EndingKind::HighRollersTriumph
        )
    }

    /// Ending title.
    pub fn title(self) -> &'static str {
        match self {
            EndingKind::DawnAtTheDoor => "Ending 1: Dawn at the Door",
            EndingKind::IronConstitution => "Ending 2: Iron Constitution",
            EndingKind::HighRollersTriumph => "Ending 3: High Roller's Triumph",
            EndingKind::LastCall => "Ending 4: Last Call in Limbo",
            EndingKind::MutualCollapse => "Ending 5: Mutual Collapse",
            EndingKind::VoidBlackout => "Ending 6: The Void Blackout",
            EndingKind::SovereignsCocktail => "Ending 7: Sovereign's Cocktail",
        }
    }

    /// Short subtitle badge.
    pub fn subtitle(self) -> &'static str {
        match self {
            EndingKind::DawnAtTheDoor => "Standard Victory",
            EndingKind::IronConstitution => "Flawless Victory",
            EndingKind::HighRollersTriumph => "Trickster Victory",
            EndingKind::LastCall => "Standard Defeat",
            EndingKind::MutualCollapse => "Draw Ending",
            EndingKind::VoidBlackout => "Frost Trauma Ending",
            EndingKind::SovereignsCocktail => "Overdose Ruin Ending",
        }
    }

    /// Atmospheric epilogue text shown on the ending screen and unlocked ledger cards.
    pub fn epilogue(self) -> &'static str {
        match self {
            EndingKind::DawnAtTheDoor => {
                "Lady Vesper sets her crystal glass down with a theatrical sigh and tips her hat. \
                 The brass latch of the Pandemonium Tavern clicks open to cold morning air—your \
                 wager is won, and your soul walks free."
            }
            EndingKind::IronConstitution => {
                "Not a tremor, not a single shard of frost needed. Vesper slumps over the mahogany \
                 counter in disbelief while you stand crystal-clear. Even the spectral patrons \
                 raise a silent toast to your nerve."
            }
            EndingKind::HighRollersTriumph => {
                "A violet flash of 196-proof Spiritum seals the duel. Outmaneuvered by your own \
                 sleight of hand, the Warden concedes the table in stunned silence as golden \
                 dawn floods the cellar."
            }
            EndingKind::LastCall => {
                "The lanterns stretch into long ribbons of amber light as the tavern floor tilts. \
                 Lady Vesper taps her pocket watch with a knowing grin—your tab is overdue, and \
                 you are bound to pour drinks at Pandemonium until eternity's closing bell."
            }
            EndingKind::MutualCollapse => {
                "Both crystal goblets clatter onto the wood at the exact same instant. Neither \
                 challenger nor Warden remains upright—the wager freezes in stalemate, leaving \
                 the tavern trapped between midnight and dawn."
            }
            EndingKind::VoidBlackout => {
                "Three consecutive Ice-Shard Shocks shatter the final tether of your Soul \
                 Stability. A quiet, absolute frost claims the room before the liquor ever \
                 could, erasing the counter in pale starlight."
            }
            EndingKind::SovereignsCocktail => {
                "Taking 196-proof Spiritum on the razor's edge above 90% intoxication ignites \
                 the glass in violet alchemy. Your balance dissolves into pure mist—an abrupt, \
                 unforgiving finale to a reckless pour."
            }
        }
    }

    /// Hint displayed in the Endings Ledger before an ending is discovered.
    pub fn hint(self) -> &'static str {
        match self {
            EndingKind::DawnAtTheDoor => "Outlast Lady Vesper until her Intoxication hits 12/12.",
            EndingKind::IronConstitution => {
                "Win while staying at 4/12 Intoxication or lower with 0 Ice-Shard Shocks used."
            }
            EndingKind::HighRollersTriumph => {
                "Defeat Vesper using a Spiritum glass you injected or forced onto her."
            }
            EndingKind::LastCall => "Let your own Intoxication gauge reach 12/12 first.",
            EndingKind::MutualCollapse => {
                "Both you and Lady Vesper reach 12/12 Intoxication in the same round."
            }
            EndingKind::VoidBlackout => {
                "Use Ice-Shard Shock 3 rounds/turns in a row without letting Stability recover."
            }
            EndingKind::SovereignsCocktail => {
                "Drink a 196-proof Spiritum while already at 11/12 (>90%) Intoxication."
            }
        }
    }
}

/// Advice line from a fellow tavern patron displayed in the whisper panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PatronTip {
    pub patron_name: &'static str,
    pub quote: &'static str,
}

/// Discrete turn event emitted by the engine so the UI can spawn particles and floating popups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TurnEvent {
    PlayerDrank {
        glass_idx: usize,
        drink: DrinkKind,
        delta: i32,
        coins_gained: i32,
    },
    WardenDrank {
        glass_idx: usize,
        drink: DrinkKind,
        delta: i32,
    },
    CardPlayed(TrickCard),
    IceShockUsed {
        streak: i32,
    },
    DeceptionTriggered(WardenDeception),
    RuleChanged(RuleBreakdown),
    CoinsChanged(i32),
}
