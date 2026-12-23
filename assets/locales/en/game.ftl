# What every frontend says about a match (crates/rrmj-app/src/text/).

## Seats

wind-east = East
wind-south = South
wind-west = West
wind-north = North
# A seat that doesn't exist.
seat-unknown = Seat
place-you = You
place-right = Right
place-across = Across
place-left = Left
seat-name = { $wind } ({ $place })
# The round and which of its hands: East 2.
hand-label = { $wind } { $number }
# A seat and its points, or how they changed: South (You) +1500.
seat-points = { $seat } { $points }
points-unchanged = no change

## CPU strengths, delays and timers

difficulty-easy = Easy
difficulty-medium = Medium
difficulty-hard = Hard
delay-none = instant
timer-off = off
seconds = { $count } s
milliseconds = { $count } ms
timer-turn = turn { $seconds }s
timer-call = call { $seconds }s

## Melds and draws

meld-chi = chi
meld-pon = pon
meld-open-kan = minkan
meld-closed-kan = ankan
abortive-nine-terminals = nine terminals
abortive-four-winds = four winds
abortive-four-kongs = four kongs
abortive-four-riichis = four riichis

## A save or a replay in a list

recording-finished = { $hands ->
    [one] 1 hand
   *[other] { $hands } hands
} · { $scores }
recording-in-progress = honba { $honba } · { $scores }

## What happened: the status line and the replay's log

event-dealt = Dealt — dealer { $dealer }
event-drew = { $seat } drew { $tile }
event-discarded = { $seat } discarded { $tile }
event-riichi = { $seat } declared riichi on { $tile }
event-called = { $seat } called { $meld } from { $from } ({ $tiles })
event-dora = Dora revealed — indicator { $tile }
event-dead-wall = { $seat } drew { $tile } from the dead wall
event-kakan = { $seat } added { $tile } to a pon (kakan)
event-won = { $seat } won — { $han } han { $fu } fu
event-scores = Scores adjusted: { $changes }
event-exhaustive-draw = Exhaustive draw: { $changes }
event-hand-started = Hand started — { $hand }, honba { $honba }, dealer { $dealer }
event-abortive-draw = Abortive draw — { $kind }
event-game-ended = Game ended — { $standings }

## How a hand ended

result-won = Hand won
result-double-ron = Double ron
result-triple-ron = Triple ron
result-exhaustive-draw = Exhaustive draw
result-abortive-draw = Abortive draw
result-no-winner = No winner — the wall ran out
result-tenpai = Tenpai: { $seats }
result-noten = Noten: { $seats }
result-no-seats = —
result-kind = Kind: { $kind }
result-ended-before = This hand had already ended when it was loaded.
result-winner = Winner: { $seats }
result-win-type = Win type: { $how }
result-yaku = Yaku:
result-total = Total: { $total }
result-payments = Payments:
result-payment = { $payer } pays { $payee }: { $points }
result-changes = Score changes:
result-change = { $seat }: { $points }
result-no-change = No change
# One winner of several: West (Right) — Ron from East: 3 han, 40 fu
result-winner-of-several = { $seat } — { $how }: { $total }
win-tsumo = Tsumo
win-ron = Ron from { $seat }
han-fu = { $han } han, { $fu } fu
han-fu-limit = { $han } han, { $fu } fu ({ $limit })

## Where a replay stands

replay-position = Event { $event }/{ $total } · { $state }
replay-position-start = Event start / { $total } · { $state }
replay-playing = playing
replay-paused = paused
