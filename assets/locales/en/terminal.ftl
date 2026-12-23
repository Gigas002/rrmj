# What the terminal frontend says (crates/rrmj-ratatui/). A `$key` is the name of the key
# bound to an action, such as Esc.

## The hints under a screen, after the key

hint-navigate = navigate
hint-select = select
hint-help = help
hint-rules = rules
hint-back = back
hint-change = change
hint-continue = continue
hint-main-menu = main menu
hint-scroll = scroll
hint-page = page
hint-close = close
hint-cancel = cancel
hint-start = start
hint-save = save
hint-save-and-back = save & back
hint-import = import
hint-load = load
hint-launch = launch
hint-resume = resume
hint-filter = filter: { $tag }
filter-all = all

## Main menu

menu-title = Main menu
menu-new-game = Start game
menu-saves = Load game
menu-replays = Replays
menu-scenarios = Scenarios
menu-debug = Debug
menu-settings = Settings
menu-exit = Exit

## Lists of saves, replays and scenarios

saves-title = Load game
saves-none = No in-progress saves.
replays-title = Replays
replays-none = No finished replays.
list-return = Press { $select } or { $back } to return
scenarios-title = Scenarios
scenarios-none = No scenarios found.
scenarios-directory = Directory: { $path }
scenarios-where = Set scenarios_dir in config.toml or copy JSON packs there.
debug-title = Debug scenarios
debug-where = Repo fixtures: examples/scenarios (debug build only)

## New game

new-game-title = New game setup
new-game-human = Human
new-game-cpu = CPU ({ $difficulty })
new-game-start = Start match
field-seat = Your seat
field-cpu-delay = CPU decision delay
field-turn-timer = Turn timer
field-response-timer = Call response timer

## Resuming a save or starting a scenario

load-title = Load game — choose seat
load-what = Save: { $name }
load-confirm = Load game
scenario-title = Scenario — choose seat
scenario-what = Scenario: { $name }
scenario-confirm = Start scenario
debug-scenario-title = Debug scenario — choose seat
debug-scenario-confirm = Launch scenario
resume-played-as = Originally played as
resume-fixture-seat = Fixture seat
resume-advice = Resume in that seat unless you want to study as another player.
resume-same-seat = { $seat } (recommended)
resume-other-seat = { $seat } (study / alternate seat)

## Settings

settings-title = Settings
settings-about = Settings — changes saved when you press { $key }
settings-value = { $name }: { $value }
settings-theme = Theme
settings-rules = Rules profile
settings-difficulty = Default CPU difficulty
settings-seat = Preferred human seat
settings-file = Config file: { $path }
settings-no-file = Config file: none (--no-config): changes last until you quit
settings-keybinds = Keybinds: { $path }
settings-themes = Built-in themes: { $themes }
theme-default = Default (dark)
theme-high-contrast = High contrast

## Pause, saving, importing

pause-title = Pause
pause-about = Game paused
pause-resume = Resume
pause-save = Save game…
pause-main-menu = Return to main menu
pause-quit = Quit application
save-title = Save game
save-about = Save in-progress game (game_status = in_progress).
import-title = Import scenario
import-about = Load a scenario JSON from any path (community packs or your own).

## The table

table-title = Table
table-dealer = { $seat } · dealer
table-round = { $hand } · honba { $honba }
table-wall = Wall
table-dora = Dora
table-sticks = Riichi sticks ×{ $count } (1000 each)
table-dead-wall = Dead wall
table-riichi = RIICHI
table-meld = { $kind }:
table-river = River
table-hand = Hand
table-hand-hidden = Hand ({ $count } concealed)
phase-draw = Draw
phase-discard = Discard
phase-reaction = Reaction
phase-ended = Ended

## The actions, each before its key

actions-title = Actions
action-ron = Ron
action-pon = Pon
action-chi = Chi
action-open-kan = Open kan
action-pass = Pass
action-tsumo = Tsumo
action-riichi = Riichi
action-closed-kan = Closed kan
action-added-kan = Added kan
action-abort = Abort (9 terminals)
action-discard = Discard
actions-time-left = Time left: { $timer }
actions-chi = chi { $number }:
actions-meld = meld { $number } (open pon #{ $pon })
actions-choose-tile = { $previous }/{ $next } choose tile, { $confirm } confirm, { $cancel } cancel
actions-choose-chi = { $previous }/{ $next } or { $also } choose chi, { $confirm } confirm, { $cancel } cancel
actions-waiting = Waiting…  ({ $pause } pause, { $menu } main menu)
decision = Your decision — { $mode }
mode-normal = normal
mode-discard = pick discard
mode-riichi = pick riichi discard
mode-closed-kan = pick closed kan
mode-added-kan = pick kakan meld
mode-chi = pick chi

## Over the table: scores, results, ways to win

scores-title = Scores
scores-round = { $hand } · honba { $honba } · riichi sticks { $sticks }
scores-close = { $key } or { $back } to close
hand-result-title = Hand result
match-over-title = Match over
match-over-place = { $place }. { $seat }: { $score }
recommendations-title = Recommendations
recommendations-heading = Win path recommendations
recommendations-order = Sorted by expected points, then shanten.
recommendations-none = No candidate paths for the current hand.
recommendations-path = { $number }. { $shanten } — { $how }
recommendations-dora = dora { $count }
recommendations-aka = aka { $count }

## Replay

replay-title = Replay
replay-status = { $position } · View { $seat } · { $phase } · { $title } · { $play } play/pause · { $previous }/{ $next } step · { $view } seat · { $back } back
replay-match-start = match start
replay-at-start = Match start
replay-info-title = Replay info
replay-seed = Seed: { $seed }
replay-hands = Hands in log: { $count }
replay-saved-at = Hand at save: { $hand } · honba { $honba }
replay-scores = Scores at cursor:
replay-score = { $seat }: { $score }
replay-playback = Playback:
replay-start-end = { $start }/{ $end } — start/end
replay-hand-keys = { $next }/{ $previous } — next/previous hand
replay-view-keys = { $keys } — view seat
replay-log = Event log ({ $up }/{ $down } scroll, { $total } total)

## Help: the sections of the keybinds file, and what each key does

help-title = Help
help-table = At the table
help-replay = Replay (the tile keys step)
help-scenarios = Scenario lists
help-menu = Menus
help-global = Everywhere
help-overlay = Overlays
key-quit = Quit
key-help = Keybind help
key-back = Back / cancel
key-main-menu = Return to main menu (table)
key-menu-up = Menu up
key-menu-down = Menu down
key-menu-select = Select
key-menu-toggle = Change value
key-menu-cycle = Change value / next seat
key-pass = Pass
key-ron = Ron
key-pon = Pon
key-chi = Chi
key-open-kan = Open kan
key-kakan = Added kan (kakan)
key-closed-kan = Closed kan
key-tsumo = Tsumo
key-riichi = Riichi
key-abort = Abort (nine terminals)
key-discard = Discard
key-tile-previous = Previous tile
key-tile-next = Next tile
key-confirm = Confirm
key-continue = Continue
key-rules = Rules / yaku reference
key-scores = Scores
key-recommendations = Win path recommendations
key-rules-alternate = Rules, second key
key-scroll-up = Scroll up
key-scroll-down = Scroll down
key-page-up = Scroll a page up
key-page-down = Scroll a page down
key-play-pause = Play / pause
key-replay-start = To the start
key-replay-end = To the end
key-next-hand = Next hand
key-previous-hand = Previous hand
key-view-seat-1 = View seat 1
key-view-seat-2 = View seat 2
key-view-seat-3 = View seat 3
key-view-seat-4 = View seat 4
key-filter = Next tag filter
key-import = Import from a path

## The rules

rules-title = Riichi Mahjong Cheatsheet

## The status line

status-error = Error: { $error }
status-main-menu = Returned to main menu
status-unsaved = Unsaved match will be lost — press { $key } again to leave (save from the pause menu)
status-no-saves = No in-progress saves found
status-no-replays = No finished replays found
status-no-scenarios = No scenarios in { $path }
status-no-scenarios-import = No scenarios in { $path } (press { $key } to import)
status-only-in-progress = Only in-progress saves can be loaded
status-save-finished = Save is already finished
status-enter-save-path = Enter a file path to save
status-no-match = No match to save
status-saved = Saved to { $path }
status-save-failed = Save failed: { $error }
status-loaded = Loaded save as { $seat }
status-loaded-other-seat = Loaded save as { $seat } (saved seat was { $saved })
status-match-started = Match started (pause menu to save)
status-replay = Replay: { $title }
status-enter-scenario-path = Enter a scenario file path
status-import-failed = Import failed: { $error }
status-scenario = Scenario: { $title }
status-debug = Debug: { $title }
