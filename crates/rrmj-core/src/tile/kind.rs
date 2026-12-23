use std::cmp::Ordering;
use std::fmt;

/// A suit of numbered tiles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Suit {
    /// Characters (manzu), written `m`.
    Man,
    /// Circles (pinzu), written `p`.
    Pin,
    /// Bamboo (souzu), written `s`.
    Sou,
}

impl Suit {
    /// The three suits, in sort order.
    pub const ALL: [Self; 3] = [Self::Man, Self::Pin, Self::Sou];

    /// Its letter in tile notation: `m`, `p` or `s`.
    pub const fn as_char(self) -> char {
        match self {
            Self::Man => 'm',
            Self::Pin => 'p',
            Self::Sou => 's',
        }
    }

    /// The suit a notation letter names, if any.
    pub const fn from_char(ch: char) -> Option<Self> {
        match ch {
            'm' => Some(Self::Man),
            'p' => Some(Self::Pin),
            's' => Some(Self::Sou),
            _ => None,
        }
    }
}

/// A wind: a tile, a seat's wind or the round's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Wind {
    /// East.
    East,
    /// South.
    South,
    /// West.
    West,
    /// North.
    North,
}

impl Wind {
    /// The four winds, in turn order.
    pub const ALL: [Self; 4] = [Self::East, Self::South, Self::West, Self::North];

    /// Its letter in tile notation: `E`, `S`, `W` or `N`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::East => "E",
            Self::South => "S",
            Self::West => "W",
            Self::North => "N",
        }
    }
}

/// A dragon tile.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dragon {
    /// The white dragon (haku), written `wd`.
    White,
    /// The green dragon (hatsu), written `gd`.
    Green,
    /// The red dragon (chun), written `rd`.
    Red,
}

impl Dragon {
    /// The three dragons, in sort order.
    pub const ALL: [Self; 3] = [Self::White, Self::Green, Self::Red];

    /// Its label in tile notation: `wd`, `gd` or `rd`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::White => "wd",
            Self::Green => "gd",
            Self::Red => "rd",
        }
    }

    /// The dragon a notation label names, if any.
    pub fn from_label(label: &str) -> Option<Self> {
        match label {
            "wd" => Some(Self::White),
            "gd" => Some(Self::Green),
            "rd" => Some(Self::Red),
            _ => None,
        }
    }
}

/// One of the 34 tile faces, sorted by suit (man, pin, sou, winds, dragons) then rank.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TileKind {
    /// A character tile, rank 1-9.
    Man(u8),
    /// A circle tile, rank 1-9.
    Pin(u8),
    /// A bamboo tile, rank 1-9.
    Sou(u8),
    /// A wind tile.
    Wind(Wind),
    /// A dragon tile.
    Dragon(Dragon),
}

impl TileKind {
    /// How many faces there are.
    pub const COUNT: usize = 34;

    /// Every face, in sort order (the order of [`TileKind::index`]).
    pub fn all() -> impl Iterator<Item = Self> {
        (1..=9)
            .map(Self::Man)
            .chain((1..=9).map(Self::Pin))
            .chain((1..=9).map(Self::Sou))
            .chain(Wind::ALL.map(Self::Wind))
            .chain(Dragon::ALL.map(Self::Dragon))
    }

    /// Its place in sort order, 0 to 33: man 1-9, pin 1-9, sou 1-9, winds, dragons. For
    /// counting tiles in an array.
    pub const fn index(self) -> usize {
        match self {
            Self::Man(rank) => rank as usize - 1,
            Self::Pin(rank) => 9 + rank as usize - 1,
            Self::Sou(rank) => 18 + rank as usize - 1,
            Self::Wind(wind) => 27 + wind as usize,
            Self::Dragon(dragon) => 31 + dragon as usize,
        }
    }

    /// Its suit, for a numbered tile.
    pub fn suit(self) -> Option<Suit> {
        match self {
            Self::Man(_) => Some(Suit::Man),
            Self::Pin(_) => Some(Suit::Pin),
            Self::Sou(_) => Some(Suit::Sou),
            _ => None,
        }
    }

    /// Its rank, 1-9, for a numbered tile.
    pub fn rank(self) -> Option<u8> {
        match self {
            Self::Man(r) | Self::Pin(r) | Self::Sou(r) => Some(r),
            _ => None,
        }
    }

    fn category(self) -> u8 {
        match self {
            Self::Man(_) => 0,
            Self::Pin(_) => 1,
            Self::Sou(_) => 2,
            Self::Wind(_) => 3,
            Self::Dragon(_) => 4,
        }
    }

    fn sub_key(self) -> u8 {
        match self {
            Self::Man(r) | Self::Pin(r) | Self::Sou(r) => r,
            Self::Wind(w) => w as u8,
            Self::Dragon(d) => d as u8,
        }
    }
}

impl PartialOrd for TileKind {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for TileKind {
    fn cmp(&self, other: &Self) -> Ordering {
        self.category()
            .cmp(&other.category())
            .then_with(|| self.sub_key().cmp(&other.sub_key()))
    }
}

impl fmt::Display for TileKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Man(r) => write!(f, "{r}m"),
            Self::Pin(r) => write!(f, "{r}p"),
            Self::Sou(r) => write!(f, "{r}s"),
            Self::Wind(w) => f.write_str(w.as_str()),
            Self::Dragon(d) => f.write_str(d.as_str()),
        }
    }
}
