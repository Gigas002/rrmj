use crate::Error;
use crate::action::{Action, KanIntent};
use crate::event::Event;
use crate::hand::{Hand, KanForm, Meld, MeldKind};
use crate::rules::{RulesConfig, RulesRegistry, WinTimingFlags};
use crate::scoring::WinType;
use crate::state::calls::{
    CallKind, can_kakan, chi_actions, closed_kan_options, kakan_options, kamicha, resolve_chi,
    resolve_closed_kan, resolve_kakan_tile, resolve_open_kan, resolve_pon, upgrade_pon_to_open_kan,
};
use crate::state::end_reason::HandEndReason;
use crate::state::reaction::{ReactionKind, ReactionState, call_kind};
use crate::tile::Tile;
use crate::wall::{DealResult, WALL_SIZE, Wall};

/// Seats at the table.
pub const SEAT_COUNT: usize = 4;

/// Phase of an in-progress hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum HandPhase {
    /// The current seat draws.
    Draw,
    /// The current seat discards, or declares a win, riichi or a kan.
    Discard,
    /// Seats may call or win on a discard (or on a tile added to a pon).
    Reaction,
    /// The hand is over.
    Ended,
}

/// In-progress hand: seats, rivers, wall, and turn order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandState {
    dealer: usize,
    current_actor: usize,
    pub(crate) phase: HandPhase,
    pub(super) hands: [Hand; 4],
    pub(super) discards: [Vec<Tile>; SEAT_COUNT],
    /// Each seat's discards that another seat called: gone from its river, but still
    /// furiten for it.
    pub(super) called_discards: [Vec<Tile>; SEAT_COUNT],
    wall: Wall,
    pub(crate) reaction: Option<ReactionState>,
    /// Most recent table discard (stays visible until called or replaced).
    pub(crate) last_discard: Option<(usize, Tile)>,
    pub(crate) config: RulesConfig,
    pub(crate) scores: [i32; 4],
    pub(crate) riichi: [bool; 4],
    pub(crate) table_riichi_sticks: u8,
    pub(crate) honba: u8,
    pub(crate) last_draw: Option<Tile>,
    pub(crate) first_discards: [Option<Tile>; SEAT_COUNT],
    pub(crate) is_dealer_first_turn: bool,
    pub(crate) temporary_furiten: [bool; 4],
    pub(crate) riichi_furiten: [bool; 4],
    /// Ippatsu still possible after riichi (voided by any call or kan).
    pub(crate) ippatsu_live: [bool; 4],
    pub(crate) double_riichi: [bool; 4],
    /// Any chi/pon/open-kan call has resolved this hand (blocks double riichi).
    pub(crate) calls_made: bool,
    /// True when `last_draw` came from a rinshan replacement tile.
    pub(crate) is_rinshan_draw: bool,
    /// Live-wall draws taken during play (excludes initial deal and rinshan).
    pub(crate) live_draws: [u8; 4],
    pub(crate) end_reason: Option<HandEndReason>,
    /// Round wind of the match this hand belongs to (set by [`crate::Game`]).
    pub(crate) round_wind: crate::game::RoundWind,
    /// Kuikae: plain tiles the current actor may not discard right after a
    /// chi or pon (the called tile, and the far end of a chi sequence).
    pub(crate) kuikae_forbidden: Vec<Tile>,
}

impl HandState {
    /// A hand from a fresh deal: every seat at the starting points, no sticks.
    pub fn from_deal(wall: Wall, deal: DealResult, config: RulesConfig) -> Self {
        let starting = config.starting_points;
        Self::from_deal_with_carry(wall, deal, config, [starting; 4], 0, 0)
    }

    /// A hand from a deal, carrying the match's scores, honba and riichi sticks over.
    pub fn from_deal_with_carry(
        wall: Wall,
        deal: DealResult,
        config: RulesConfig,
        scores: [i32; 4],
        honba: u8,
        table_riichi_sticks: u8,
    ) -> Self {
        Self {
            dealer: deal.dealer,
            current_actor: deal.dealer,
            phase: HandPhase::Discard,
            hands: deal.hands,
            discards: std::array::from_fn(|_| Vec::new()),
            called_discards: std::array::from_fn(|_| Vec::new()),
            wall,
            reaction: None,
            last_discard: None,
            config,
            scores,
            riichi: [false; 4],
            table_riichi_sticks,
            honba,
            last_draw: None,
            first_discards: [None; SEAT_COUNT],
            is_dealer_first_turn: true,
            temporary_furiten: [false; 4],
            riichi_furiten: [false; 4],
            ippatsu_live: [false; 4],
            double_riichi: [false; 4],
            calls_made: false,
            is_rinshan_draw: false,
            live_draws: [0; SEAT_COUNT],
            end_reason: None,
            round_wind: crate::game::RoundWind::East,
            kuikae_forbidden: Vec::new(),
        }
    }

    /// Round wind used for yakuhai and fu (East unless set by the match).
    pub fn round_wind(&self) -> crate::game::RoundWind {
        self.round_wind
    }

    /// Round wind as a tile.
    pub fn round_wind_tile(&self) -> Tile {
        Tile::wind(match self.round_wind {
            crate::game::RoundWind::East => crate::tile::Wind::East,
            crate::game::RoundWind::South => crate::tile::Wind::South,
        })
    }

    /// Sets the round wind; the match sets it when it deals.
    pub fn set_round_wind(&mut self, round_wind: crate::game::RoundWind) {
        self.round_wind = round_wind;
    }

    /// How the hand ended, once it has.
    pub fn end_reason(&self) -> Option<HandEndReason> {
        self.end_reason.clone()
    }

    /// The dealer's seat.
    pub const fn dealer(&self) -> usize {
        self.dealer
    }

    /// The seat whose turn it is.
    pub const fn current_actor(&self) -> usize {
        self.current_actor
    }

    /// The hand's phase.
    pub const fn phase(&self) -> HandPhase {
        self.phase
    }

    /// Seat `seat`'s tiles.
    pub fn hand(&self, seat: usize) -> &Hand {
        &self.hands[seat]
    }

    /// Seat `seat`'s discards, in order.
    pub fn discards(&self, seat: usize) -> &[Tile] {
        &self.discards[seat]
    }

    /// Seat `seat`'s discards that another seat called, in order.
    pub fn called_discards(&self, seat: usize) -> &[Tile] {
        &self.called_discards[seat]
    }

    /// The wall.
    pub fn wall(&self) -> &Wall {
        &self.wall
    }

    /// The wall, to change (tests and scenarios).
    pub fn wall_mut(&mut self) -> &mut Wall {
        &mut self.wall
    }

    /// Seat `seat`'s first discard, once made.
    pub fn first_discard(&self, seat: usize) -> Option<Tile> {
        self.first_discards[seat]
    }

    /// Whether the hand is over.
    pub fn is_ended(&self) -> bool {
        self.phase == HandPhase::Ended
    }

    /// The discard seats may respond to now, during a reaction.
    pub fn pending_call(&self) -> Option<crate::agent::PendingCall> {
        self.reaction
            .as_ref()
            .map(|reaction| crate::agent::PendingCall {
                discarder: reaction.discarder,
                tile: reaction.tile,
            })
    }

    /// The most recent discard on the table, until it is called or another is made.
    pub fn last_discard(&self) -> Option<crate::agent::PendingCall> {
        self.last_discard
            .map(|(discarder, tile)| crate::agent::PendingCall { discarder, tile })
    }

    /// Tile just drawn (or rinshan) for the current actor during discard phase.
    pub fn last_drawn_tile(&self) -> Option<Tile> {
        self.last_draw
    }

    pub(crate) fn is_chankan_window(&self) -> bool {
        self.reaction
            .as_ref()
            .is_some_and(|reaction| reaction.kind == ReactionKind::Kakan)
    }

    /// What `seat` may do now; empty when it may do nothing.
    pub fn legal_actions_for(&self, seat: usize) -> Vec<Action> {
        match self.phase {
            HandPhase::Draw if seat == self.current_actor => vec![Action::Draw],
            HandPhase::Discard if seat == self.current_actor => {
                let mut actions = Vec::new();
                let profile = RulesRegistry::get(self.config.profile).ok();
                if self.can_abort_nine_terminals(seat) {
                    actions.push(Action::AbortiveNineTerminals);
                }
                if self.can_tsumo(seat) {
                    actions.push(Action::Tsumo);
                }
                if self.riichi[seat] {
                    // Riichi: only the drawn tile may be discarded (tsumogiri), and a
                    // closed kan only of that tile when it leaves the waits unchanged.
                    if let Some(drawn) = self.last_draw {
                        actions.push(Action::Discard(drawn));
                        if self.can_declare_kan() {
                            for tile in closed_kan_options(self.hands[seat].concealed()) {
                                if profile.is_some_and(|p| {
                                    p.riichi_kan_allowed(self.hand(seat), drawn, tile, &self.config)
                                }) {
                                    actions.push(Action::Kan(KanIntent::Closed { tile }));
                                }
                            }
                        }
                    } else if let Some(&tile) = self.hands[seat].concealed().tiles().last() {
                        // No draw to throw (restored snapshot): any tile keeps the game moving.
                        actions.push(Action::Discard(tile));
                    }
                    return actions;
                }
                if self.can_declare_riichi(seat) {
                    for &tile in self.hands[seat].concealed().tiles() {
                        if profile.is_some_and(|p| {
                            p.is_riichi_discard(self.hand(seat), tile, &self.config)
                        }) {
                            actions.push(Action::Riichi { discard: tile });
                        }
                    }
                }
                let concealed = self.hands[seat].concealed().tiles();
                // Calls are only offered when a discard outside the kuikae ban
                // remains; the fallback covers hand-built snapshots.
                let all_banned = concealed
                    .iter()
                    .all(|t| self.kuikae_forbidden.contains(&t.plain()));
                for tile in concealed.iter().copied() {
                    if all_banned || !self.kuikae_forbidden.contains(&tile.plain()) {
                        actions.push(Action::Discard(tile));
                    }
                }
                // No kan straight after chi/pon (the kuikae ban is set exactly then).
                if self.kuikae_forbidden.is_empty() && self.can_declare_kan() {
                    for tile in closed_kan_options(self.hands[seat].concealed()) {
                        actions.push(Action::Kan(KanIntent::Closed { tile }));
                    }
                    for meld_index in kakan_options(&self.hands[seat]) {
                        actions.push(Action::Kan(KanIntent::Added { meld_index }));
                    }
                }
                actions
            }
            HandPhase::Reaction => self.legal_reaction_actions(seat),
            _ => Vec::new(),
        }
    }

    /// What the current seat may do now.
    pub fn legal_actions(&self) -> Vec<Action> {
        self.legal_actions_for(self.current_actor)
    }

    /// Next seat that must submit a reaction, if any.
    pub fn pending_reaction_seat(&self) -> Option<usize> {
        if self.phase != HandPhase::Reaction {
            return None;
        }
        (0..SEAT_COUNT).find(|&seat| self.can_respond(seat))
    }

    pub(crate) fn resolve_all_passed_reaction(&mut self) -> Result<(), Error> {
        let reaction = self.reaction.take().ok_or(Error::ReplayMismatch {
            detail: "reaction resolve without reaction state",
        })?;
        self.phase = HandPhase::Draw;
        self.current_actor = super::calls::kamicha(reaction.discarder);
        Ok(())
    }

    /// Plays `action` for `seat` and returns what happened.
    ///
    /// # Errors
    ///
    /// [`Error::HandEnded`] after the end; an action the seat may not take now
    /// ([`Error::IllegalAction`] and the like).
    pub fn apply(&mut self, seat: usize, action: Action) -> Result<Vec<Event>, Error> {
        if self.phase == HandPhase::Ended {
            return Err(Error::HandEnded);
        }

        if !self.legal_actions_for(seat).contains(&action) {
            return Err(self.illegal_action_error(seat, action));
        }

        match self.phase {
            HandPhase::Ended => Err(Error::HandEnded),
            HandPhase::Reaction => self.apply_reaction(seat, action),
            HandPhase::Draw | HandPhase::Discard => {
                if seat != self.current_actor {
                    return Err(Error::WrongActor {
                        expected: self.current_actor,
                        actual: seat,
                    });
                }
                match action {
                    Action::Draw => self.apply_draw(seat),
                    Action::Discard(tile) => self.apply_discard(seat, tile),
                    Action::Riichi { discard } => self.apply_riichi(seat, discard),
                    Action::Tsumo => {
                        let tile = self.last_draw.ok_or(Error::CannotWin)?;
                        self.resolve_win(seat, WinType::Tsumo, tile)
                    }
                    Action::Kan(KanIntent::Closed { tile }) => self.apply_closed_kan(seat, tile),
                    Action::Kan(KanIntent::Added { meld_index }) => {
                        self.apply_kakan(seat, meld_index)
                    }
                    Action::Kan(KanIntent::Open) => Err(Error::IllegalAction {
                        action,
                        phase: self.phase,
                    }),
                    Action::AbortiveNineTerminals => self.apply_abortive_nine_terminals(seat),
                    _ => Err(Error::IllegalAction {
                        action,
                        phase: self.phase,
                    }),
                }
            }
        }
    }

    /// Plays the hand out without calls or wins: each seat draws and discards the tile
    /// `pick_discard` picks, and passes on every discard. Returns every event, the deal first.
    ///
    /// # Errors
    ///
    /// An action the picker chose that isn't legal.
    pub fn play_out_discards<F>(&mut self, mut pick_discard: F) -> Result<Vec<Event>, Error>
    where
        F: FnMut(&HandState, usize) -> Tile,
    {
        let mut events = vec![Event::Dealt {
            dealer: self.dealer,
        }];

        while !self.is_ended() {
            match self.phase {
                HandPhase::Draw => {
                    events.extend(self.apply(self.current_actor, Action::Draw)?);
                }
                HandPhase::Discard => {
                    let seat = self.current_actor;
                    let tile = pick_discard(self, seat);
                    events.extend(self.apply(seat, Action::Discard(tile))?);
                }
                HandPhase::Reaction => {
                    for seat in 0..SEAT_COUNT {
                        if self.can_respond(seat) {
                            events.extend(self.apply(seat, Action::Pass)?);
                        }
                    }
                }
                HandPhase::Ended => break,
            }
        }

        Ok(events)
    }

    /// The tiles in hands, melds, rivers and the wall, and a tile being added to a pon: the
    /// set's size while nothing is lost.
    pub fn accounted_tile_count(&self) -> usize {
        let in_hands: usize = self.hands.iter().map(|h| h.total_tiles()).sum();
        let in_rivers: usize = self.discards.iter().map(|d| d.len()).sum();
        let in_wall = self.wall.tiles_in_walls();
        // Kakan reactions hold a tile removed from hand but not yet in a river.
        // Discard reactions reference the last river tile — already counted above.
        let in_reaction = self
            .reaction
            .as_ref()
            .filter(|r| r.kind == ReactionKind::Kakan)
            .map(|_| 1)
            .unwrap_or(0);
        in_hands + in_rivers + in_wall + in_reaction
    }

    /// Checks that hands, rivers and walls hold exactly the 136-tile set
    /// (each kind four times; red fives only with aka dora, one per suit).
    pub fn validate_tile_conservation(&self) -> Result<(), Error> {
        let count = self.accounted_tile_count();
        if count != WALL_SIZE {
            return Err(Error::TileConservation {
                expected: WALL_SIZE,
                actual: count,
            });
        }

        let mut tiles: Vec<Tile> = self.wall.wall_tiles().collect();
        for (hand, river) in self.hands.iter().zip(&self.discards) {
            tiles.extend(hand.concealed().tiles());
            for meld in hand.melds() {
                tiles.extend(meld.tiles());
            }
            tiles.extend(river);
        }
        if let Some(reaction) = self
            .reaction
            .as_ref()
            .filter(|r| r.kind == ReactionKind::Kakan)
        {
            tiles.push(reaction.tile);
        }
        tiles.sort();
        let mut expected = crate::tile::standard_set(self.config.aka_dora);
        expected.sort();
        if tiles != expected {
            let count_of = |set: &[Tile], tile: Tile| set.iter().filter(|t| **t == tile).count();
            let tile = expected
                .iter()
                .chain(&tiles)
                .copied()
                .find(|&t| count_of(&tiles, t) != count_of(&expected, t))
                .unwrap_or(tiles[0]);
            return Err(Error::InvalidTileSet {
                tile,
                expected: count_of(&expected, tile),
                actual: count_of(&tiles, tile),
            });
        }
        Ok(())
    }

    /// Lossless hand snapshot for match recordings.
    #[cfg(feature = "serde")]
    pub fn to_snapshot(&self) -> crate::replay::HandSnapshot {
        crate::replay::HandSnapshot {
            dealer: self.dealer,
            current_actor: self.current_actor,
            phase: self.phase,
            hands: self.hands.clone(),
            discards: self.discards.clone(),
            called_discards: self.called_discards.clone(),
            wall: self.wall.snapshot(),
            reaction: self.reaction.clone(),
            last_discard: self.last_discard,
            scores: self.scores,
            riichi: self.riichi,
            table_riichi_sticks: self.table_riichi_sticks,
            honba: self.honba,
            last_draw: self.last_draw,
            first_discards: self.first_discards,
            is_dealer_first_turn: self.is_dealer_first_turn,
            temporary_furiten: self.temporary_furiten,
            riichi_furiten: self.riichi_furiten,
            ippatsu_live: self.ippatsu_live,
            double_riichi: self.double_riichi,
            calls_made: self.calls_made,
            is_rinshan_draw: self.is_rinshan_draw,
            live_draws: self.live_draws,
            kuikae_forbidden: self.kuikae_forbidden.clone(),
            end_reason: self.end_reason.clone(),
        }
    }

    /// The hand a snapshot saved, played on under `config`.
    ///
    /// # Errors
    ///
    /// A snapshot that doesn't hold: its wall, tile counts or phase.
    #[cfg(feature = "serde")]
    pub fn from_snapshot(
        snapshot: crate::replay::HandSnapshot,
        config: RulesConfig,
    ) -> Result<Self, Error> {
        let wall = Wall::from_snapshot(snapshot.wall)?;
        let state = Self {
            dealer: snapshot.dealer,
            current_actor: snapshot.current_actor,
            phase: snapshot.phase,
            hands: snapshot.hands,
            discards: snapshot.discards,
            called_discards: snapshot.called_discards,
            wall,
            reaction: snapshot.reaction,
            last_discard: snapshot.last_discard,
            config,
            scores: snapshot.scores,
            riichi: snapshot.riichi,
            table_riichi_sticks: snapshot.table_riichi_sticks,
            honba: snapshot.honba,
            last_draw: snapshot.last_draw,
            first_discards: snapshot.first_discards,
            is_dealer_first_turn: snapshot.is_dealer_first_turn,
            temporary_furiten: snapshot.temporary_furiten,
            riichi_furiten: snapshot.riichi_furiten,
            ippatsu_live: snapshot.ippatsu_live,
            double_riichi: snapshot.double_riichi,
            calls_made: snapshot.calls_made,
            is_rinshan_draw: snapshot.is_rinshan_draw,
            live_draws: snapshot.live_draws,
            end_reason: snapshot.end_reason,
            round_wind: crate::game::RoundWind::East,
            kuikae_forbidden: snapshot.kuikae_forbidden,
        };
        state.validate_tile_conservation()?;
        state.validate_seats()?;
        Ok(state)
    }

    /// Checks every seat and meld index a snapshot names, so a hand-edited or hostile file
    /// is an error here rather than a panic later: the dealer, the seat to act, the
    /// reaction's discarder and its kakan pon, and the winners.
    #[cfg(feature = "serde")]
    fn validate_seats(&self) -> Result<(), Error> {
        let invalid = |detail: String| Err(Error::InvalidRecording { detail });
        for (name, seat) in [
            ("dealer", self.dealer),
            ("current_actor", self.current_actor),
        ] {
            if seat >= SEAT_COUNT {
                return invalid(format!("hand.{name} {seat} is not a seat (0-3)"));
            }
        }
        if let Some(reaction) = &self.reaction {
            let seat = reaction.discarder;
            if seat >= SEAT_COUNT {
                return invalid(format!(
                    "hand.reaction.discarder {seat} is not a seat (0-3)"
                ));
            }
            match (reaction.kind, reaction.kakan_meld_index) {
                (ReactionKind::Kakan, Some(index)) => {
                    let is_pon = self.hands[seat]
                        .melds()
                        .get(index)
                        .is_some_and(|meld| meld.kind() == MeldKind::Pon);
                    if !is_pon {
                        return invalid(format!(
                            "hand.reaction.kakan_meld_index {index} is not a pon of seat {seat}"
                        ));
                    }
                }
                (ReactionKind::Kakan, None) => {
                    return invalid("hand.reaction of kind Kakan has no kakan_meld_index".into());
                }
                (ReactionKind::Discard, Some(_)) => {
                    return invalid("hand.reaction of kind Discard has a kakan_meld_index".into());
                }
                (ReactionKind::Discard, None) => {}
            }
        }
        if (self.phase == HandPhase::Reaction) != self.reaction.is_some() {
            return invalid(format!(
                "hand.phase {:?} does not match hand.reaction ({})",
                self.phase,
                if self.reaction.is_some() {
                    "set"
                } else {
                    "none"
                }
            ));
        }
        if let Some(HandEndReason::Win { winners }) = &self.end_reason
            && let Some(seat) = winners.iter().find(|&&seat| seat >= SEAT_COUNT)
        {
            return invalid(format!("hand.end_reason winner {seat} is not a seat (0-3)"));
        }
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn set_concealed(&mut self, seat: usize, tiles: Vec<Tile>) {
        *self.hands[seat].concealed_mut() = crate::hand::Concealed::from_tiles(tiles);
    }

    pub(crate) fn replace_hand(&mut self, seat: usize, hand: Hand) {
        self.hands[seat] = hand;
    }

    #[cfg(test)]
    pub(crate) fn set_hand(&mut self, seat: usize, hand: Hand) {
        self.replace_hand(seat, hand);
    }

    #[cfg(test)]
    pub(crate) fn push_discard_for_test(&mut self, seat: usize, tile: Tile) {
        self.discards[seat].push(tile);
    }

    #[cfg(test)]
    pub(crate) fn set_honba_for_test(&mut self, honba: u8) {
        self.honba = honba;
    }

    #[cfg(test)]
    pub(crate) fn set_table_riichi_sticks_for_test(&mut self, sticks: u8) {
        self.table_riichi_sticks = sticks;
    }

    fn can_respond(&self, seat: usize) -> bool {
        self.reaction
            .as_ref()
            .is_some_and(|reaction| reaction.can_respond(seat))
    }

    fn legal_reaction_actions(&self, seat: usize) -> Vec<Action> {
        let Some(reaction) = &self.reaction else {
            return Vec::new();
        };
        if !reaction.can_respond(seat) {
            return Vec::new();
        }

        let mut actions = vec![Action::Pass];
        if self.can_ron(seat) {
            actions.push(Action::Ron);
        }

        // Chankan offers ron only; a seat in riichi can't call; and nothing can be
        // called on the last discard (houtei).
        if reaction.kind == ReactionKind::Kakan
            || self.riichi[seat]
            || self.wall.live_remaining() == 0
        {
            return actions;
        }

        let concealed = self.hands[seat].concealed();
        let called = reaction.tile;

        if seat == kamicha(reaction.discarder) {
            actions.extend(chi_actions(concealed, called).into_iter().filter(
                |action| match action {
                    Action::Chi { tiles } => {
                        leaves_a_discard(concealed, called, tiles, &kuikae_for_chi(called, *tiles))
                    }
                    _ => true,
                },
            ));
        }
        if crate::state::calls::can_pon(concealed, called)
            && leaves_a_discard(
                concealed,
                called,
                &[called, called, called],
                &[called.plain()],
            )
        {
            actions.push(Action::Pon);
        }
        if self.can_declare_kan() && crate::state::calls::can_open_kan(concealed, called) {
            actions.push(Action::Kan(KanIntent::Open));
        }

        actions
    }

    /// The most specific reason `action` by `seat` isn't legal now.
    fn illegal_action_error(&self, seat: usize, action: Action) -> Error {
        let illegal = Error::IllegalAction {
            action,
            phase: self.phase,
        };
        match self.phase {
            HandPhase::Draw | HandPhase::Discard if seat != self.current_actor => {
                Error::WrongActor {
                    expected: self.current_actor,
                    actual: seat,
                }
            }
            HandPhase::Draw | HandPhase::Discard if action == Action::Tsumo => Error::CannotWin,
            HandPhase::Reaction => {
                let Some(reaction) = &self.reaction else {
                    return illegal;
                };
                if seat == reaction.discarder {
                    Error::NotReactingSeat { seat }
                } else if !reaction.can_respond(seat) {
                    Error::AlreadyResponded { seat }
                } else if action == Action::Ron {
                    if self.is_furiten(seat) {
                        Error::Furiten
                    } else {
                        Error::CannotWin
                    }
                } else if action != Action::Pass {
                    self.validate_call_action(seat, action)
                        .err()
                        .unwrap_or(illegal)
                } else {
                    illegal
                }
            }
            _ => illegal,
        }
    }

    /// A kan needs a live tile to move to the dead wall and a fifth kan is never allowed.
    fn can_declare_kan(&self) -> bool {
        self.wall.live_remaining() > 0
            && usize::from(self.wall.kan_count())
                < crate::wall::DEAD_WALL_SIZE - crate::wall::RINSHAN_START
    }

    fn apply_draw(&mut self, seat: usize) -> Result<Vec<Event>, Error> {
        if self.phase != HandPhase::Draw {
            return Err(Error::WrongPhase {
                expected: HandPhase::Draw,
                actual: self.phase,
            });
        }

        let tile = self.wall.draw_live()?;
        self.hands[seat].concealed_mut().push(tile);
        self.hands[seat].sort_concealed();
        self.last_draw = Some(tile);
        self.is_rinshan_draw = false;
        self.live_draws[seat] = self.live_draws[seat].saturating_add(1);
        self.clear_temporary_furiten(seat);
        self.phase = HandPhase::Discard;

        Ok(vec![Event::Drawn { seat, tile }])
    }

    fn apply_discard(&mut self, seat: usize, tile: Tile) -> Result<Vec<Event>, Error> {
        self.apply_discard_inner(seat, tile, false)
    }

    pub(crate) fn apply_discard_inner(
        &mut self,
        seat: usize,
        tile: Tile,
        riichi: bool,
    ) -> Result<Vec<Event>, Error> {
        if self.phase != HandPhase::Discard {
            return Err(Error::WrongPhase {
                expected: HandPhase::Discard,
                actual: self.phase,
            });
        }

        self.hands[seat].concealed_mut().remove(tile)?;
        self.discards[seat].push(tile);
        self.last_draw = None;
        self.last_discard = Some((seat, tile));
        self.kuikae_forbidden.clear();

        if self.first_discards[seat].is_none() {
            self.first_discards[seat] = Some(tile);
        }
        if seat == self.dealer {
            self.is_dealer_first_turn = false;
        }

        let events = if riichi {
            vec![
                Event::RiichiDeclared {
                    seat,
                    discard: tile,
                },
                Event::Discarded { seat, tile },
            ]
        } else {
            vec![Event::Discarded { seat, tile }]
        };

        if let Some(kind) = self.check_abortive_after_discard(seat, tile) {
            return self.resolve_abortive_draw(kind, events);
        }

        if riichi && let Some(kind) = self.check_abortive_after_riichi() {
            return self.resolve_abortive_draw(kind, events);
        }

        self.current_actor = super::next_seat(seat);
        self.phase = HandPhase::Reaction;
        self.reaction = Some(ReactionState::new(seat, tile));
        Ok(events)
    }

    fn apply_closed_kan(&mut self, seat: usize, tile: Tile) -> Result<Vec<Event>, Error> {
        let meld = resolve_closed_kan(self.hands[seat].concealed(), tile)?;
        let tiles: Vec<Tile> = meld.tiles().to_vec();

        for meld_tile in meld.tiles() {
            self.hands[seat].concealed_mut().remove(*meld_tile)?;
        }
        self.hands[seat].melds_mut().push(meld);

        let (rinshan, dora) = self.wall.apply_kan()?;
        self.hands[seat].concealed_mut().push(rinshan);
        self.hands[seat].sort_concealed();
        self.last_draw = Some(rinshan);
        self.is_rinshan_draw = true;
        self.void_ippatsu();

        let mut events = vec![
            Event::Called {
                seat,
                from: seat,
                meld: MeldKind::Kan(KanForm::Closed),
                tiles,
            },
            Event::DoraRevealed { tile: dora },
            Event::RinshanDrawn {
                seat,
                tile: rinshan,
            },
        ];

        if let Some(kind) = self.check_abortive_after_kan() {
            events.extend(self.resolve_abortive_draw(kind, Vec::new())?);
        }

        Ok(events)
    }

    fn apply_kakan(&mut self, seat: usize, meld_index: usize) -> Result<Vec<Event>, Error> {
        if self.phase != HandPhase::Discard {
            return Err(Error::WrongPhase {
                expected: HandPhase::Discard,
                actual: self.phase,
            });
        }
        if !can_kakan(&self.hands[seat], meld_index) {
            return Err(Error::InvalidCall {
                kind: CallKind::OpenKan,
                reason: "cannot kakan",
            });
        }

        let tile = resolve_kakan_tile(&self.hands[seat], meld_index)?;
        self.hands[seat].concealed_mut().remove(tile)?;

        self.phase = HandPhase::Reaction;
        self.reaction = Some(ReactionState::new_kakan(seat, tile, meld_index));
        self.void_ippatsu();

        Ok(vec![Event::KakanDeclared {
            seat,
            meld_index,
            tile,
        }])
    }

    fn complete_kakan(
        &mut self,
        seat: usize,
        meld_index: usize,
        tile: Tile,
    ) -> Result<Vec<Event>, Error> {
        let pon = self.hands[seat].melds()[meld_index].clone();
        let upgraded = upgrade_pon_to_open_kan(&pon, tile)?;
        let meld_tiles: Vec<Tile> = upgraded.tiles().to_vec();
        self.hands[seat].melds_mut()[meld_index] = upgraded;

        let (rinshan, dora) = self.wall.apply_kan()?;
        self.hands[seat].concealed_mut().push(rinshan);
        self.hands[seat].sort_concealed();
        self.last_draw = Some(rinshan);
        self.is_rinshan_draw = true;
        self.void_ippatsu();

        let mut events = vec![
            Event::Called {
                seat,
                from: seat,
                meld: MeldKind::Kan(KanForm::Open),
                tiles: meld_tiles,
            },
            Event::DoraRevealed { tile: dora },
            Event::RinshanDrawn {
                seat,
                tile: rinshan,
            },
        ];

        if let Some(kind) = self.check_abortive_after_kan() {
            events.extend(self.resolve_abortive_draw(kind, Vec::new())?);
            return Ok(events);
        }

        self.current_actor = seat;
        self.phase = HandPhase::Discard;
        Ok(events)
    }

    fn apply_reaction(&mut self, seat: usize, action: Action) -> Result<Vec<Event>, Error> {
        let Some(reaction) = &self.reaction else {
            return Err(Error::WrongPhase {
                expected: HandPhase::Reaction,
                actual: self.phase,
            });
        };

        if seat == reaction.discarder {
            return Err(Error::NotReactingSeat { seat });
        }
        if !reaction.can_respond(seat) {
            return Err(Error::AlreadyResponded { seat });
        }

        if action == Action::Ron {
            if self.is_furiten(seat) {
                return Err(Error::Furiten);
            }
            if !self.can_ron(seat) {
                return Err(Error::CannotWin);
            }
        }

        if action == Action::Pass {
            self.mark_passed_wait(seat, reaction.tile);
        }

        if action != Action::Pass && action != Action::Ron {
            self.validate_call_action(seat, action)?;
        }

        self.reaction.as_mut().unwrap().record(seat, action);

        if !self.reaction.as_ref().unwrap().is_complete() {
            return Ok(Vec::new());
        }

        self.resolve_reaction()
    }

    fn validate_call_action(&self, seat: usize, action: Action) -> Result<(), Error> {
        let reaction = self.reaction.as_ref().expect("reaction");
        let called = reaction.tile;

        match action {
            Action::Chi { tiles } => {
                if seat != kamicha(reaction.discarder) {
                    return Err(Error::InvalidCall {
                        kind: CallKind::Chi,
                        reason: "chii only from kamicha",
                    });
                }
                resolve_chi(self.hands[seat].concealed(), called, tiles)?;
            }
            Action::Pon => {
                if !crate::state::calls::can_pon(self.hands[seat].concealed(), called) {
                    return Err(Error::InvalidCall {
                        kind: CallKind::Pon,
                        reason: "cannot pon",
                    });
                }
            }
            Action::Kan(KanIntent::Open) => {
                if !crate::state::calls::can_open_kan(self.hands[seat].concealed(), called) {
                    return Err(Error::InvalidCall {
                        kind: CallKind::OpenKan,
                        reason: "cannot open kan",
                    });
                }
            }
            Action::Kan(_) => {
                return Err(Error::IllegalAction {
                    action,
                    phase: HandPhase::Reaction,
                });
            }
            _ => {
                return Err(Error::IllegalAction {
                    action,
                    phase: HandPhase::Reaction,
                });
            }
        }

        Ok(())
    }

    /// The tile a won-on kan would have added goes to its player's river, as a discard
    /// would: out of the hand already, it would be nowhere.
    fn leave_robbed_tile(&mut self, reaction: &ReactionState) {
        if reaction.kind == ReactionKind::Kakan {
            self.discards[reaction.discarder].push(reaction.tile);
        }
    }

    fn resolve_reaction(&mut self) -> Result<Vec<Event>, Error> {
        let reaction = self.reaction.take().expect("reaction state");
        let max_rons = self.config.max_rons();
        let ron_winners = reaction.ron_winners(max_rons);
        let is_chankan = reaction.kind == ReactionKind::Kakan;
        if !ron_winners.is_empty() {
            // The ronned tile stays in the discarder's river (replay does the
            // same), so the ended hand still holds all 136 tiles.
            let from = reaction.discarder;
            let win_tile = reaction.tile;
            self.leave_robbed_tile(&reaction);
            return self.resolve_multi_ron(
                ron_winners,
                WinType::Ron { from },
                win_tile,
                WinTimingFlags { is_chankan },
            );
        }

        if reaction.kind == ReactionKind::Kakan {
            let seat = reaction.discarder;
            let meld_index = reaction
                .kakan_meld_index
                .expect("kakan reaction missing meld index");
            return self.complete_kakan(seat, meld_index, reaction.tile);
        }

        let Some((caller, action)) = reaction.winning_call() else {
            if self.wall.live_remaining() == 0 {
                return self.resolve_exhaustive_draw(Vec::new());
            }
            self.phase = HandPhase::Draw;
            self.current_actor = kamicha(reaction.discarder);
            return Ok(Vec::new());
        };

        let called = reaction.tile;
        let discarder = reaction.discarder;
        let resolved = match action {
            Action::Chi { tiles } => resolve_chi(self.hands[caller].concealed(), called, tiles)?,
            Action::Pon => resolve_pon(self.hands[caller].concealed(), called)?,
            Action::Kan(KanIntent::Open) => {
                resolve_open_kan(self.hands[caller].concealed(), called)?
            }
            _ => unreachable!("winning call must be chi/pon/open kan"),
        };

        let meld_kind = resolved.meld.kind();
        let meld_tiles: Vec<Tile> = resolved.meld.tiles().to_vec();

        self.take_called_discard(discarder)
            .ok_or(Error::InvalidCall {
                kind: CallKind::Pon,
                reason: "no discard to call",
            })?;

        for tile in resolved.remove_from_concealed {
            self.hands[caller].concealed_mut().remove(tile)?;
        }

        self.hands[caller].melds_mut().push(resolved.meld);
        self.calls_made = true;
        self.void_ippatsu();
        self.kuikae_forbidden = kuikae_for_call(action, called);

        let mut events = vec![Event::Called {
            seat: caller,
            from: discarder,
            meld: meld_kind,
            tiles: meld_tiles,
        }];

        if matches!(call_kind(action), Some(CallKind::OpenKan)) {
            let (rinshan, dora) = self.wall.apply_kan()?;
            self.hands[caller].concealed_mut().push(rinshan);
            self.hands[caller].sort_concealed();
            self.last_draw = Some(rinshan);
            self.is_rinshan_draw = true;
            events.push(Event::DoraRevealed { tile: dora });
            events.push(Event::RinshanDrawn {
                seat: caller,
                tile: rinshan,
            });

            if let Some(kind) = self.check_abortive_after_kan() {
                events.extend(self.resolve_abortive_draw(kind, Vec::new())?);
                return Ok(events);
            }
        }

        self.current_actor = caller;
        self.phase = HandPhase::Discard;
        Ok(events)
    }

    /// Takes `discarder`'s last discard out of its river for a call; `None` when the river
    /// is empty.
    pub(super) fn take_called_discard(&mut self, discarder: usize) -> Option<Tile> {
        let tile = self.discards[discarder].pop()?;
        self.called_discards[discarder].push(tile);
        if self.last_discard == Some((discarder, tile)) {
            self.last_discard = None;
        }
        Some(tile)
    }

    /// Applies one recorded event (for replay). Does not validate wall tile order.
    pub fn apply_event(&mut self, event: &Event) -> Result<(), Error> {
        match event {
            Event::Dealt { dealer } => {
                if self.dealer != *dealer {
                    return Err(Error::ReplayMismatch {
                        detail: "dealer does not match dealt event",
                    });
                }
            }
            Event::HandStarted { .. } => {
                self.last_discard = None;
            }
            Event::Drawn { seat, tile } => {
                self.hands[*seat].concealed_mut().push(*tile);
                self.hands[*seat].sort_concealed();
                self.last_draw = Some(*tile);
                self.is_rinshan_draw = false;
                self.live_draws[*seat] = self.live_draws[*seat].saturating_add(1);
                self.current_actor = *seat;
                self.phase = HandPhase::Discard;
                let _ = self.wall.draw_live();
            }
            Event::Discarded { seat, tile } => {
                self.hands[*seat].concealed_mut().remove(*tile)?;
                self.discards[*seat].push(*tile);
                self.last_draw = None;
                self.last_discard = Some((*seat, *tile));
                self.kuikae_forbidden.clear();
                if self.first_discards[*seat].is_none() {
                    self.first_discards[*seat] = Some(*tile);
                }
                if *seat == self.dealer {
                    self.is_dealer_first_turn = false;
                }
            }
            Event::RiichiDeclared { seat, discard: _ } => {
                let is_first_discard = self.first_discards[*seat].is_none();
                self.scores[*seat] = self.scores[*seat].saturating_sub(1_000);
                self.table_riichi_sticks = self.table_riichi_sticks.saturating_add(1);
                self.riichi[*seat] = true;
                self.ippatsu_live[*seat] = true;
                if is_first_discard && !self.calls_made {
                    self.double_riichi[*seat] = true;
                }
            }
            Event::Called {
                seat,
                from,
                meld,
                tiles,
            } if from == seat => {
                // Kans from the seat's own tiles: no discard is taken.
                match meld {
                    MeldKind::Kan(KanForm::Closed) => {
                        let meld = replay_build_meld(*meld, tiles, None)?;
                        for tile in meld.tiles() {
                            self.hands[*seat].concealed_mut().remove(*tile)?;
                        }
                        self.hands[*seat].melds_mut().push(meld);
                    }
                    MeldKind::Kan(KanForm::Open) => {
                        let declared = self
                            .reaction
                            .take()
                            .filter(|reaction| reaction.kind == ReactionKind::Kakan)
                            .ok_or(Error::ReplayMismatch {
                                detail: "kakan completed without a declaration",
                            })?;
                        let meld_index =
                            declared.kakan_meld_index.ok_or(Error::ReplayMismatch {
                                detail: "kakan declaration without a meld index",
                            })?;
                        let pon = self.hands[*seat].melds().get(meld_index).cloned().ok_or(
                            Error::ReplayMismatch {
                                detail: "kakan meld index out of range",
                            },
                        )?;
                        self.hands[*seat].melds_mut()[meld_index] =
                            upgrade_pon_to_open_kan(&pon, declared.tile)?;
                    }
                    _ => {
                        return Err(Error::ReplayMismatch {
                            detail: "only a kan can be called from the seat's own tiles",
                        });
                    }
                }
                self.current_actor = *seat;
                self.phase = HandPhase::Discard;
                self.reaction = None;
                self.void_ippatsu();
            }
            Event::Called {
                seat,
                from,
                meld,
                tiles,
            } => {
                let called = self
                    .take_called_discard(*from)
                    .ok_or(Error::ReplayMismatch {
                        detail: "no discard to complete call event",
                    })?;
                let meld = replay_build_meld(*meld, tiles, Some(called))?;
                // Every meld tile came from the hand except one copy of the
                // called tile (a pon holds three equal tiles).
                let mut from_river = Some(called);
                for &tile in meld.tiles() {
                    if from_river == Some(tile) {
                        from_river = None;
                    } else {
                        self.hands[*seat].concealed_mut().remove(tile)?;
                    }
                }
                self.kuikae_forbidden = match meld.kind() {
                    crate::hand::MeldKind::Chi => {
                        let tiles: [Tile; 3] =
                            meld.tiles().try_into().map_err(|_| Error::ReplayMismatch {
                                detail: "chi event without three tiles",
                            })?;
                        kuikae_for_chi(called, tiles)
                    }
                    crate::hand::MeldKind::Pon => vec![called.plain()],
                    _ => Vec::new(),
                };
                self.hands[*seat].melds_mut().push(meld);
                self.current_actor = *seat;
                self.phase = HandPhase::Discard;
                self.reaction = None;
                self.calls_made = true;
                self.void_ippatsu();
            }
            Event::DoraRevealed { tile: _ } => {
                let _ = self.wall.apply_kan();
                self.void_ippatsu();
            }
            Event::RinshanDrawn { seat, tile } => {
                self.hands[*seat].concealed_mut().push(*tile);
                self.hands[*seat].sort_concealed();
                self.last_draw = Some(*tile);
                self.is_rinshan_draw = true;
            }
            Event::KakanDeclared {
                seat,
                meld_index,
                tile,
            } => {
                self.hands[*seat].concealed_mut().remove(*tile)?;
                self.phase = HandPhase::Reaction;
                // As in live play: the added tile waits in the chankan window.
                self.reaction = Some(ReactionState::new_kakan(*seat, *tile, *meld_index));
                self.void_ippatsu();
            }
            Event::Won { seat, .. } => {
                self.phase = HandPhase::Ended;
                if let Some(reaction) = self.reaction.take() {
                    self.leave_robbed_tile(&reaction);
                }
                if !matches!(self.end_reason, Some(HandEndReason::Win { .. })) {
                    self.end_reason = Some(HandEndReason::Win {
                        winners: vec![*seat],
                    });
                }
            }
            Event::ScoresAdjusted { deltas } => {
                self.apply_deltas(deltas);
            }
            Event::ExhaustiveDraw { deltas, .. } => {
                self.apply_deltas(deltas);
                self.phase = HandPhase::Ended;
                self.reaction = None;
                self.end_reason = Some(HandEndReason::ExhaustiveDraw);
            }
            Event::AbortiveDraw { kind } => {
                self.phase = HandPhase::Ended;
                self.reaction = None;
                self.end_reason = Some(HandEndReason::AbortiveDraw(*kind));
            }
            Event::GameEnded { .. } => {}
        }
        Ok(())
    }

    /// Completes reaction-phase bookkeeping after a discard event in replay.
    pub fn apply_discard_followup(&mut self, seat: usize) -> Result<(), Error> {
        self.current_actor = super::next_seat(seat);
        self.phase = HandPhase::Reaction;
        let tile = *self.discards[seat].last().ok_or(Error::ReplayMismatch {
            detail: "discard follow-up without tile",
        })?;
        self.reaction = Some(ReactionState::new(seat, tile));
        Ok(())
    }
}

fn replay_build_meld(kind: MeldKind, tiles: &[Tile], called: Option<Tile>) -> Result<Meld, Error> {
    match kind {
        MeldKind::Chi => {
            let arr: [Tile; 3] = tiles.try_into().map_err(|_| Error::ReplayMismatch {
                detail: "chi event has wrong tile count",
            })?;
            let called = called.ok_or(Error::ReplayMismatch {
                detail: "chi event missing called tile",
            })?;
            Meld::chi(arr, called)
        }
        MeldKind::Pon => {
            let arr: [Tile; 3] = tiles.try_into().map_err(|_| Error::ReplayMismatch {
                detail: "pon event has wrong tile count",
            })?;
            let called = called.ok_or(Error::ReplayMismatch {
                detail: "pon event missing called tile",
            })?;
            Meld::pon(arr, called)
        }
        MeldKind::Kan(KanForm::Open) => {
            let arr: [Tile; 4] = tiles.try_into().map_err(|_| Error::ReplayMismatch {
                detail: "open kan event has wrong tile count",
            })?;
            let called = called.ok_or(Error::ReplayMismatch {
                detail: "open kan event missing called tile",
            })?;
            Meld::open_kan(arr, called)
        }
        MeldKind::Kan(KanForm::Closed) => {
            let arr: [Tile; 4] = tiles.try_into().map_err(|_| Error::ReplayMismatch {
                detail: "closed kan event has wrong tile count",
            })?;
            Meld::closed_kan(arr)
        }
    }
}

/// Discards banned right after a call (kuikae): the called tile, and for a
/// chi taken at one end, the tile that would extend the run at the other end.
fn kuikae_for_call(action: Action, called: Tile) -> Vec<Tile> {
    match action {
        Action::Chi { tiles } => kuikae_for_chi(called, tiles),
        Action::Pon => vec![called.plain()],
        _ => Vec::new(),
    }
}

fn kuikae_for_chi(called: Tile, tiles: [Tile; 3]) -> Vec<Tile> {
    let mut banned = vec![called.plain()];
    let (Some(suit), Some(rank)) = (called.suit(), called.rank()) else {
        return banned;
    };
    let low = tiles.iter().filter_map(|t| t.rank()).min().unwrap_or(rank);
    let high = tiles.iter().filter_map(|t| t.rank()).max().unwrap_or(rank);
    if rank == low && high < 9 {
        banned.push(Tile::numbered(suit, high + 1));
    } else if rank == high && low > 1 {
        banned.push(Tile::numbered(suit, low - 1));
    }
    banned
}

/// Whether, after removing the call's own tiles from `concealed`, some tile
/// outside the kuikae ban is left to discard.
fn leaves_a_discard(
    concealed: &crate::hand::Concealed,
    called: Tile,
    meld: &[Tile],
    banned: &[Tile],
) -> bool {
    let mut rest = concealed.tiles().to_vec();
    let mut skipped_called = false;
    for tile in meld {
        if !skipped_called && tile.matches_identity(called) {
            skipped_called = true;
            continue;
        }
        if let Some(pos) = rest.iter().position(|t| t.matches_identity(*tile)) {
            rest.remove(pos);
        }
    }
    rest.iter().any(|t| !banned.contains(&t.plain()))
}
