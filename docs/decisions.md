# Logger: decisions

Each call about the design: what it is, why, and what was turned down. [design.md](design.md) cites these by number.

**Decided** means the designer chose it. **Proposed** means it came out of design talk and has not been confirmed: ask before building on it. When one is settled, change its status here and in design.md, and keep the entry, with what was turned down, so it is not argued again. Add new calls at the end, never renumber.

## D1. A top-down 2D logging game about progression

**Decided.** You start with an axe, fell a tree, cut it smaller and take it to your warehouse. Purchases move you from carrying by hand to a cow, a small truck and a tractor.

## D2. No physics

**Decided.** Physics brings bugs and extra code, and a load that tumbles, snags or wedges is frustrating, which works against the cozy feel.

- Trunks fall onto grid cells chosen in advance (D17). Towed things follow their puller's path and do not collide.
- The engine's `physics` crate is not used.

Turned down: a felled tree that can get stuck in a ravine. It needs simulation, and it is the kind of frustration this rules out.

## D3. You drive every vehicle; nothing is automated

**Decided.** Getting a tractor does not mean it works on its own: you still drive it. It stays satisfying because you see much more progress for the same effort.

Turned down: equipment that removes the player's job, which leaves the late game with nothing to do.

## D4. One premade map

**Decided.** A single map made by hand lets the difficulty be placed with control, such as a bridge in a fixed spot.

## D5. The warehouse is a menu, not a place

**Decided.** You do not control the warehouse directly, and it barely needs showing. It offers a few simple upgrades for its size, the orders to browse and new equipment to buy.

## D6. The bridge is broken, in a fixed place, and you pay to repair it

**Decided.**

**Proposed** addition: a shallow ford nearby that you can cross on foot or with the cow. You reach the far bank early but can bring back only what an animal can drag. Then the repair buys throughput, a truck across, not the existence of a place you have never seen.

Turned down: a pure pay-to-unlock gate, since the far side is abstract until you stand on it.

Settled by D47 (2026-12-02): the ford, crossed at the walk's pace on foot or with the cow, never by truck, and the repair paid at the bridge's sign, $2,000.

## D7. A railroad already crosses your land; late in the game you buy a station far away

**Decided.** The rail line is there from the start. Late in the game, far from the warehouse, you buy a station to ship wood back.

**Proposed**:

- The line is in view from the starting area, so trains pass while you drag logs by hand: a goal shown without a word.
- The station moves logs, not you. A train comes on a schedule, you load a flatcar before it arrives, the load turns up at the warehouse, and you still drive back. "The train is due in four minutes: one more tree, or seal the car now?" is a choice the world gives you.

Turned down: the station as a fast-travel point for the player, which turns a place into a menu.

## D8. Nothing left on the ground blocks travel

**Decided** in aim: stumps and debris must not make hauling frustrating.

**Decided** rule (2026-11-29, before M2): stumps are decoration with no collision, so you walk and drive over them. Standing trees block; stumps do not. A stump grinder can be a late, cosmetic purchase for a tidy clearing, never a fix for an obstacle.

## D9. Planting is on a hidden grid, refused up front

**Proposed.** Plantings snap to a grid nobody sees, and each sprite is offset a few pixels at random and varies in size and tint, so it reads as a natural forest. Every tree owns one cell. That gives spacing, room to fell and cheap lookups at once. A taken or too-close cell is refused when you try, with a red ghost outline.

Turned down:

- A radius check: it lets trees be wedged into awkward pockets that are bad to drive through later.
- Trees that stop growing when crowded: it punishes, much later, a choice the player could not see when making it. In a cozy game a sapling that quietly never grows is a betrayal.

## D10. A day and night cycle with no failure state

**Proposed.** The light changes, so hours feel like they pass and the far map has a mood at dusk. Nothing is lost by staying up. Sleep is an offer: it skips to morning and is where the bookkeeping runs (saplings grow, orders refresh, the game saves). Night shrinks how far you see, so work is slower and less pleasant but still possible, and headlights are a purchase that matters.

Turned down: needing to sleep, or a stamina bar. It is a timer that punishes you for being far from home, which gets annoying on long trips.

## D11. Cabins: a second place to sleep, save and stash logs

**Proposed.** A cabin by far timber is a place to sleep and save, and a small store for logs not yet hauled, so a long trip need not end with a full drive home. Choosing its site, by the good wood or by the rail line, is a real decision.

**Settled** (2026-12-04) by D79: one cabin on the map's site, fixed up with logs, a bed and no store; the headlights by D80.

## D12. The cow's cost is where it can go, not upkeep

**Proposed.** The cow is slow, but it goes where vehicles cannot: the dense woods and the ford.

Settled in part by D27 (2026-11-29): it is slow only with a log on its sled, and it goes through the dense woods because it follows your trail and collides with nothing. The ford is settled by D47 (2026-12-02): the cow wades it behind the logger. That it needs no feeding stays *Proposed*.

Turned down: a cow that needs feeding. It is a stamina bar by another name, the same upkeep D10 turns down.

## D13. Every tool keeps a use

**Proposed.** If the truck makes the cow pointless, buying the cow feels wasted. Give each one ground or a job the next cannot do: the cow in the dense woods and the ford, the truck on roads.

## D14. Cutting and hauling are two tracks bought in turn

**Proposed.** Cutting (axe, bow saw, chainsaw, tractor) and hauling (hand, cow, truck, bridge, rail) are priced so the next purchase is usually on the track that is behind. It closes the midgame gap, where you own a truck but still swing an axe by hand.

## D15. Distance is the difficulty curve

**Proposed.** Trees near home are used up, so you must go farther. Better species grow farther out and better orders ask for them, so you also want to. Each hauling step is faster than the last, so a trip takes about the same time as the distance grows, and the late game is not long empty drives.

Turned down: tree toughness as the difficulty curve. It only makes the same job slower.

## D16. Orders name a species and a length

**Decided** (2026-11-29, before M3). "12 oak, 3 m" makes bucking a puzzle: an 11 m trunk gives three 3 m pieces and a 2 m offcut that sells only as scrap.

## D17. Felling direction is a grid choice with a preview

**Decided** (2026-11-29, before M2). You fell in the direction you face, one of the four, and a ghost shows the cells the trunk will cover whenever you face a tree in reach. A direction is blocked by a standing tree, a building, water, the map's edge, another felled trunk, the rail line (its rails and ballast) or the logger. A blocked ghost is red, and only the last chop is refused: the chops before it land, so you can notch a tree and come round to its other side. You still plan where a tree goes down, without physics (D2).

Turned down: showing the ghost only on the last chop or two, and refusing every chop toward a blocked side.

## D18. Chopping: tap or hold `a`, six chops a pine

**Decided** (2026-11-29, before M2). Each press of `a` facing a tree swings the axe once, about 0.4 s, and holding `a` keeps swinging. A pine takes 6 chops with the axe, about 2.5 s held. The count and the swing's timing are tuning.

Turned down: one press a chop with no repeat (10 chops), and a hold-to-fill bar with no chops shown.

## D19. A meter is 4 pixels

**Decided** (2026-11-29, before M2), the scale half of Open question 5. A meter of trunk is 4 px, half a map cell, so a 0.5 m bucking step is 2 px. Pine trunks are 8 to 11 m by a hash of the tree, 32 to 44 px, 4 to 6 cells. A trunk is a cell wide.

Turned down: 8 px a meter (a pine 64 to 88 px, a quarter of the screen, so felling needs a lot of open room) and 2 px a meter (a felled trunk shorter than the standing tree is drawn).

## D20. Everything standing casts a shadow down and to the right

**Decided** (2026-11-29, after M2), asked for by the designer: buildings, trees and the rest cast shadows. The light is from the top left, as every sprite is shaded, so each shadow falls down and right of what casts it. Every shadow is drawn with `Blend::Darker` (the engine's A100), one shade darker along the ground's own ramp, all in one run after the ground, so two that overlap darken once and every figure stands over them. A pine casts a patch round its foot reaching right past its canopy (`pine_shadow`); a stump a small one (`pine_stump_shadow`); the warehouse its own sprite drawn 4 px right and 3 down, so a band shows along its right side and under its front; a lying trunk its box a pixel down and right (as since M2). A tree's shadow stays put while the tree shakes and is never flipped, since the light does not move. The logger keeps the round shadow under their feet the designer saw in M1.

Turned down: each tree's own sprite drawn darker and offset, as the warehouse is (most of it hides under the canopy, so it reads as an outline, not a shadow on the ground); a translucent black (leaves the palette).

## D21. Diagonals move a pixel a step on both axes

**Decided** (2026-11-29, after M2), the designer's answer when diagonal walking still jittered. The logger walks in eight directions, and on a diagonal moves one pixel every step on x and on y together, as smooth as a straight line, so a diagonal is faster than a straight line by the square root of two (85 px/s along it against 60). The body and the camera move in whole pixels, so a speed that moves on some steps and not others makes the whole world hitch under the camera: the 40 px/s an axis chosen after M1, two pixels in three steps, hitched 20 times a second.

Turned down: a pixel every other step on both axes (an even beat too, but a diagonal 30% slower than a straight line), and walking in four directions only.

Fixed after M4, when the designer saw a loaded diagonal stutter: at 30 px/s, half a pixel a step, the map's `move_body` rounds a half up, so a step going up or left lands a frame later than one going down or right, and a diagonal up and right or down and left stepped x and y on alternate frames. The walk now keeps its own beat, a count of sixtieths of a pixel shared by both axes, and gives the map whole pixels only, so both axes step on the same frames every way. Speeds are whole pixels a second.

## D22. Bucking: cut mode, a mark in half meters, swings to cut

**Decided** (2026-11-29, before M3). Standing on or facing a trunk with no tree in reach, `a` opens cut mode and the logger stands still. A mark lies across the trunk at the half meter nearest them; the arrows along the trunk slide it a half meter a press, repeating when held, and it steps over cuts already made, so one mode cuts a whole trunk at 3, 6 and 9 m. A cut takes 3 swings of the axe at the mark, holding `a` keeps swinging, and moving the mark starts the count again, so a faster tool (the bow saw) has something to speed up. `b` leaves. Beside the mark, the lengths of the two pieces it would make, as text in the 8×8 font, and a tick each meter from the cut or end before it. Order lengths join the ticks in M5.

Chosen while building it, not asked: a piece can be cut again down to 0.5 m, but the crown's tip, an 8 px sprite, is never cut shorter than 2 m; a cut keeps the trunk's id on the butt side and gives the tip side a new one; after a cut the mark rests on it, and `a` does nothing until it moves.

Turned down: no mode, the mark under the logger's feet as they walk along the trunk; one press cutting at once; meter ticks alone, or the mark alone.

## D23. Carrying by hand: one piece, by weight, slow when heavy

**Decided** (2026-11-29, before M4). The logger carries one piece at a time on the shoulder. A piece weighs its length times its species' weight a meter, and the limit lets a pine piece of up to 4 m lift, so a felled pine (8 to 11 m) must be bucked before it is carried, and a heavier species carries shorter. Over half the limit, a pine piece over 2 m, the logger walks at half speed: 30 px/s along an axis and 30 on each axis on a diagonal, the only slower speeds with an even beat (D21). A light piece costs nothing.

`a` was already cut mode's at a trunk (D22), so at a piece a tap of `a` opens cut mode and holding it 0.3 s lifts the piece; cut mode now opens when `a` is let go. Every piece can still be cut, however short.

Chosen while building it, not asked: a piece held too heavy is refused out loud (`lift_refused`) and letting go then opens nothing; carrying, the logger neither chops nor cuts; `b` puts the piece down from the edge of the cell under their feet, the way they face, refused where a fall would be blocked, onto any cell another piece lies on included, with a ghost showing where it would lie.

Turned down: several pieces stacked up to a total weight; half speed for any load, or no slowdown; `a` lifting any piece light enough, which would leave such a piece uncuttable by hand.

## D24. Stock counts pieces; the drop zone is in front of the door

**Decided** (2026-11-29, before M4). The warehouse's stock holds up to 12 pieces of any length to start, since orders count pieces (D16). Carrying a piece inside the drop zone, a patch of the yard in front of the door outlined on the ground, `a` puts it into stock; a full warehouse refuses it (`stock_full`). Capacity upgrades come with the shop (M5).

Chosen while building it, not asked: the zone is 4 cells by 2 right below the door; stock shows as a woodpile of its pieces beside the warehouse, two stacks of six.

Turned down: capacity in meters, 40 m to start.

## D25. A hint bar names what the keys do now

**Decided** (2026-11-29, after M4), asked for by the designer so a player knows what to press. One line of text on an ink band along the bottom of the screen lists the actions open right now, each key in yellow and its words in cream, and changes as the logger moves: "Z chop" at a tree, "Z cut  hold Z lift" at a piece, "Z cut here  <> move mark  X done" in cut mode, "Z deliver 3/12  X put down" in the drop zone. Where nothing can be done it says why: "blocked: fell another way", "too heavy to lift", "stock full 12/12". An action that would be refused is not offered. Keys are named as the window and the web page read them, Z for `a` (Space too) and X for `b`, since a keyboard player does not know `a` is Z. It shows whenever there is something to do and is hidden otherwise; `hints = false` under `[hud]` in the tuning turns it off.

Turned down: a label over the logger's head, which covers trees and cut mode's lengths; the buttons' own names, A and B; hints that fade once an action has been done a few times.

## D26. The warehouse menu: orders filled whole and replaced at once, scrap, and a shop of two

**Decided** (2026-11-29, before M5), the designer's answers to four questions.

- **Scrap.** Any piece in stock sells as scrap from the menu, at a low rate a meter, about a fifth of an order's, so offcuts never clog the stock.
- **The board before there are mornings.** It always shows 3 orders, and a filled one is replaced at once by a new one drawn from the seeded `Rng`. The morning refresh (D10, *Proposed*) is added on top in M8.
- **Filling.** All at once: an order is filled only when the stock holds its whole count, takes those pieces and pays in full. Counts stay well under the stock's 12.
- **The shop's first items.** The cow and its sled, which is only owned until M6 builds it, and a bigger warehouse, 12 pieces to 18, so money has a use that can be felt in M5.

Chosen while building it, not asked:

- The menu opens with `a` in the drop zone with empty hands, when no tree is in reach and no piece is at hand (a piece lying in the zone keeps `a` for cutting and lifting). Open, the logger stands still. Three tabs, orders, stock and shop, turned with left and right, round the ends; up and down pick a row and stop at the ends; `a` acts once a press; `b` closes. The money shows in the menu only.
- An order asks for 2 to 4 pieces of 2, 2.5, 3, 3.5 or 4 m of pine, the lengths one person carries, and no two orders on the board ask for the same length. It pays $10 a meter. A piece counts for an order by its species and its exact length, with the crown's tip or without, and the first such pieces in stock are taken.
- Scrap is $2 a meter of pine, sold one piece a press from the stock's tab, which lists the stock by kind, shortest first, the last piece in of a kind going first. A kind an order asks for is marked "wanted" and sells all the same.
- The cow is $500 and the bigger warehouse $150. Each is bought once; bought, it reads "owned".
- In cut mode, a yellow tick either side of the trunk marks where a cut would make a piece an order asks for, measured from the cut or end before the mark as the meter ticks are (D22).
- The hint bar names what `a` does on the row picked, or why it does nothing: "need 2 more", "short $380", "owned".

Turned down: no scrap in M5; a hand-written list of orders in a fixed sequence, and a board that runs dry until M8; orders filled piece by piece with their progress kept on the board; a shop of the cow alone.

## D27. The cow is led, follows your trail, and is slow only with a log

**Decided** (2026-11-29, before M6), the designer's answers to four questions. It answers Open question 4 and settles D12 in part and D2's rule for towed things.

- **Moving it.** You lead it. The cow follows the exact trail you walked, the sled behind it. Neither collides with anything, so they cannot snag on trees, and you can walk through them. You take the lead at the cow and can let go to leave it standing.
- **Its speed.** Slow when loaded: leading it with an empty sled you walk at full speed, and with a log on the sled at half speed, the same as carrying a heavy piece. The trip out is not a slog, and a tree comes home in one slow trip where carrying takes four.
- **The ford.** Left to M12. The homestead has no river, so M6 builds the cow in the homestead woods only, and the cow crosses the ford when the river is built.
- **Whole logs.** You put the log down off the sled anywhere, the yard included, and buck it there, a few steps from the door. It can also go into stock whole from the drop zone, as one piece, where for now it only sells as scrap.

Chosen while building it, not asked:

- Bought, the cow stands in the yard left of the door. `a` at it takes the lead, with empty hands, no tree in reach and no piece at hand, which have `a` first. `b` with empty hands and an empty sled lets go. Leading, you still chop, cut, carry and open the menu.
- The sled takes what you cannot lift. Leading the cow, holding `a` at a piece over your limit (over 4 m of pine) puts it on the sled, a whole trunk too; a piece you can lift goes in your arms as before. So the cow changes nothing about carrying by hand, a sled's load is always a heavy one, and you can bring a log on the sled and a piece in your arms at once. The sled holds one log and has no weight limit.
- `b` puts the sled's log down as a piece carried is put down: from the cell under your feet, the way you face, where the ghost shows, refused where it is blocked. It does not drop where the sled is, which you cannot aim. A piece in your arms is put down or delivered before the sled's log. With a log on the sled, `b` unloads before it lets go, so a loaded cow is never left standing.
- The cow keeps 16 px of trail behind you and the sled 14 behind the cow. The log is drawn from the sled toward where the sled was the log's length ago, so it swings round a turn behind the sled. That is drawing only: on a turn among trees it can show across a tree's foot, under the tree.
- No tree falls on the cow or its sled: they block a fall as the logger's own body does.
- The hint bar says "Z lead cow", "hold Z load sled", "X let go", and "hauling 11 m" when the log has no room to be put down.

Turned down: walking beside the cow, or driving it as a first vehicle, each needing collision of its own, so it could be stopped where you are not; a cow slow whenever it is led; a stream with a ford added to the homestead now; orders for whole logs once you own the cow; a drop zone that refuses a whole log. Not asked, and turned down while building: an empty sled taking any piece, since a light piece on the sled would slow you where carrying it would not.

## D28. The passing train: bells, a closed track, a train that waits, and smoke over the trees

**Decided** (2026-11-30, before M7), the designer's answers to three questions. It answers Open question 8 and settles the part of D7 the homestead's line uses.

- **Who is on the track.** Bells ring at the crossing a few seconds before a train comes. From then until it has passed, the track is closed: no one steps onto it. Anyone already on it, the logger, the cow or its sled, is never hit or pushed: the train stops short of them and waits until the track ahead is clear. A cozy crossing that holds you back, with no physics and no failure.
- **The schedule.** Until M8 brings days, a train passes every 3 minutes, the first 30 s after the start so it is seen early, alternating north and south. Both numbers are tuning.
- **In view from the start.** The map stays: the line is about 56 cells east of the yard, past the edge of the view from the door. The engine trails a long plume of smoke that drifts west over the woods, drawn over everything, so it shows from the yard and you walk east to watch the train.

Chosen while building it, not asked:

- The track is the rail cells, two wide, the map's whole height. The ballast either side is open. The gate is a rule of the logger's walk: a step that would newly put their feet's box on the closed track, or on the train, is not taken, axis by axis, so they slide along the edge. Stepping off, or along it, is always allowed. The cow and sled follow the trail and never step onto the track by themselves.
- A train is a steam engine and four flatcars of logs, 12 px wide and 156 long, at 120 px/s, 2 px a step. It enters from beyond the map's edge, so it is never seen appearing, and leaves past the other. It slows to 1 px a step within 32 px of where it must stop, stops 12 px short of whatever is on the track ahead, and pulls away again at 1 px a step for half a second.
- Red signals stand at the crossing's corners and flash while the track is closed.
- A puff of smoke leaves the funnel every 2 steps while the engine is on the map and drifts about 40 px/s west for 9 s, swelling over the first third of its life to a radius of about 7 and thinning over the last. Each puff takes its own share of the drift and the size from a hash of its count, not the `Rng`, so the plume billows and the orders' draws stay as they were. It is drawn over every figure of the world, a stone-gray circle with a cream core while young, in the palette. `Blend::Lighter` was tried in thought and dropped: it steps the pines' lightest green not at all, so the smoke would vanish over the canopy. The plume reaches the view from the door.
- The train keeps puffing while it is held, so its smoke gathers over the crossing.
- A train due while the last is still out waits for it to leave.
- The hint bar adds "train passing" while the gate holds the logger back.
- Starts `train_due` (the logger on the road four cells west of the rails, a train south due in a second), `on_track` (that, standing on the rails at the crossing) and `cow_on_track` (that, leading the cow, which stands on the rails behind them).

Turned down: a train that just waits, with no warning, which lets the logger hold it for ever with nothing to say the track is closing; a train drawn over whatever is on the track; one that nudges people off it; a train every 90 s or every 6 minutes; moving the line into the view from the yard, which reshapes the clearing.

## D29. Days of 15 minutes, a dim blue night with a lantern, and sleep from the menu

**Decided** (2026-11-30, before M8), the designer's answers to four questions. It settles D10 for M8.

- **The day.** 15 minutes from dawn to dawn: about 10 of day, 1 of dusk, 3 of night and 1 of dawn. A train passes every 3 minutes, five a day, at the same times each day.
- **Night.** Dim blue, not black: the world stays readable, darker and bluer. The logger's lantern lights itself at dusk, about 6 cells round them, and the warehouse's windows glow. Nothing is hidden at night; it is a mood, and work goes on.
- **Sleep.** A row in the warehouse's menu, offered from dusk until dawn, skips to the next morning. That morning's bookkeeping takes the unfilled order that has waited longest off the board and a new one takes its row. Sleep is an offer: morning comes without it, with no bookkeeping.
- **Saving.** Left out at first: the shipped player wrote no file, so the game could not save until the engine could; when it could, sleep was to be where it saves. `cargo play --resume` covered development. The engine saves since its A115 (commit `18764b8`, 2026-11-30), and sleep saves since the same day, as below.

Chosen while building it, not asked:

- The clock is steps of the day, from morning: day, dusk, night, dawn, then morning again and the day's count goes up. The game starts on the morning of day 1.
- The light is the engine's light layer over the world, under the hint bar and the menu. By day there is none. Through dusk the ambient goes from white through a warm evening to the night's blue, and through dawn back again, a step at a time. The lantern is a warm light of 4 bands, dithered, 48 px round the logger, lit from halfway through dusk to halfway through dawn; the warehouse's two windows and the engine's lamp, a cone ahead of it, are lit then too, and a signal's lamp glows red when it is lit.
- The menu has a fourth tab, Sleep, with one row: "Sleep till morning" from dusk until dawn, and dimmed "Sleep after dusk" by day, when `a` does nothing and the hint bar says "not till dusk". The menu's title shows the day and the part of it, "Day 2 dusk".
- Sleeping closes the menu and fades the world out over a second, during which the buttons do nothing; the morning's bookkeeping runs, and the world fades in over a second. A train out on the line, and its smoke, are gone by morning, and the next train is due at the first of the day's times.
- The oldest unfilled order is the one with the lowest id. Its replacement is drawn as a filled order's is: from the `Rng`, of a length no other order on the board asks for.
- Saving (2026-11-30, once the engine could, A115). The save is made at the morning sleep brings, `Morning { slept: true }`, not as sleep begins, so it holds the morning's bookkeeping: the new day, the board after its rotation, the saplings grown. A morning without sleep does not save. The save is `save::Kept`, the game's own type and small (about 800 bytes): its `version`, the day, the money, the stock, the board, what was bought, the saplings in hand, the woods (the map's pines felled, by their cells; the pines grown from saplings; the stumps; the saplings growing; the trunks and pieces lying on the ground), the log on the sled, and the next id. A load builds a new game at the map's own start, whatever the tuning's `start` says, so a scenario never mixes with a save, and puts those back: it wakes at home on that morning, the logger in front of the door, the cow, if bought, standing in the yard unled with its log on the sled, the first train due. The rest is a new game's: where the logger stood, a piece in their arms, the cow's lead, the next train's heading, a half-chopped tree's chops, and the `Rng`, which starts from the seed. Every field of `Kept` defaults, so a save missing a field loads it as a new game has it; a save of a newer `version` is refused, and the game starts fresh. `Kept` reuses the state's `Piece`, `Order`, `Trunk`, `Stump` and `Sapling`, so a field added to one of those needs `#[serde(default)]` for older saves to load.

Turned down: a day of 10 or 24 minutes; a night nearly black outside the lantern, which hides the work; a night of color alone with no lantern; sleep at any hour with a whole new board each morning; a bed in the yard; holding M8 until the engine can save.

## D30. Sound effects, one for each thing that happens, and no music yet

**Decided** (2026-11-30, after M8), at the designer's ask: "add sounds". It answers Open question 7 for sound effects; music stays open.

Chosen while building it, not asked:

- Sounds follow events, as the engine plays them (`Game::sound`), so the game's step is unchanged and a test of an event covers its sound. The names live in `src/sound.rs`, the sounds in `assets/sounds.toml`, each set by hand from sfxr's fields rather than a preset's draw, so each is a material: noise for wood, low and dull for the axe, lower and long for a falling tree, sharp for a crack; square for coins and the buzz; sine for the bell and the day's tones; a saw through a low-pass for the moo.
- Every refusal (a blocked fall, too heavy, nowhere to put down, stock full, an order short, too dear) is one low buzz, so a refusal is known by ear.
- The crossing's bell rings each time its lamps change while it warns (a new `Bell` event, about three times a second for the 5 s, 15 rings), not the whole time the train is out, so a logger holding the train on the rails is not rung at. Each ring dies away in 0.23 s, before the next.
- The train leaving and the order rotated off in the night are silent: the first comes as the train runs off the map, the second under the morning's chime.
- Every sound is under a second and peaks under 0.95, so none clips, and all of them can overlap.

Turned down for now: music, which the engine plays only as one-shot sounds; footsteps, which would be an event each step; a sound for moving through the menu, which has no event; a train's rumble, which would need a sound that follows the train.

The sfxr sounds were made again as layers on 2026-11-30 (D32).

## D31. Saplings by the bundle, planted ahead of the logger, a full pine in 4 mornings

**Decided** (2026-11-30, before M9), the designer's answers to three questions. It settles D9 for M9.

- **Saplings.** The shop sells them by the bundle, 5 for $25, as often as there is money. The count in hand shows in the hint bar, and `a` plants one ahead of the logger.
- **Growth.** 4 stages over 4 mornings: planted, a sprout; then a seedling, a sapling, a young pine; and on the 4th morning a full pine to fell, about an hour of play.
- **When.** Every morning, slept or not. Staying up costs nothing (D29); growth is not sleep's bookkeeping.

Chosen while building it, not asked:

- A sapling's trunk is in the map cell just ahead of the logger's feet, the first that their feet do not overlap, and its tree cell is the one that holds it. Its look, the nudge, flip and stretch it will have as a pine, comes from a hash of that cell, as the map's pines' do.
- Only grass takes a sapling. A cell is refused, with the ghost red and the same buzz as every refusal, when it is not grass, when its tree cell already holds a tree or sapling, when one of the 8 cells round it holds a standing trunk or sapling (too close), when a felled trunk or piece lies on it, or when the cow, its sled or its trail is on it.
- A stump does not take its tree cell: planting there clears it, so a felled clearing can be replanted without a grinder (D8).
- A sapling is solid from the day it is planted, a cell of the solid kind `sapling` that draws nothing under its sprite, so nothing is on it when it grows into a pine, and no tree falls on it.
- With saplings in hand and nothing else for `a` to do, the ghost shows on the cell ahead, cream or red, as the felling ghost does; with none, nothing shows.
- Planting is instant: no swing and no wait.

Turned down: saplings one at a time, or free; 3 or 7 mornings; growth only after sleep; refusing stumps' cells; saplings that are not solid until grown, which could grow under the logger or a trunk.

## D32. The sounds made again as layers, to sound like a lumberjack's and not a space game's

**Decided** (2026-11-30, after saving), at the designer's ask: "apply it", of the engine's draft of the game's sounds as layers. The designer had said the sfxr sounds were "more like a retro space game than a lumberjack game"; the engine's `docs/sound-design.md` measured why (the chop was 0.06 s of noise with half its energy above 1,658 Hz, a hiss) and built layers (A112), sounds that vary (A116) and what a sound is made of in `cargo sim sound` (A117), and wrote this game's sounds again as a draft beside its own WAV files.

- `assets/sounds.toml` is that draft: `chop` is the engine's preset of that name, the one the designer called "much better" of six versions (half its energy under 307 Hz, 32%, 18% and 17% in its three loudest bands, at a tenth in 52 ms); `bite` a knock a touch higher with fibres; `fell` the `tree_fall` preset, 1.8 s of a creak, cracks, the crown through the air, the landing and branches settling; `split` a crack, `lift` a drag, `thud` a thud, `stack` two knocks of wood on wood; `plant` and `let_go` soft pats; the coin, the scrap, the purchase, sleep and morning notes on a wooden bar or chime; the bell a hand bell; and every refusal two dull notes falling on a damped bar.
- Each keeps the energy its sfxr sound had, but four that cannot hold it under full scale with room to spare: `fell` -22 dB (was -16.7), `split` -31.5 (-29.2), `lift` -25 (-23.1) and `stack` -25 (-22.3).
- `chop`, `bite`, `split`, `thud`, `stack` and `plant`, which happen over and over, vary: each play is one of four blows, chosen by the engine by the frame, so a replay plays the same ones and the game's code and `Rng` are unchanged. Signals, the bell, the coin, the refusal, the whistle, are the same every time.
- `moo` and `whistle` stay sfxr's: an animal and a whistle with steam in it want a recording, which no preset is. The moo was made again the same day (D33).
- No event's sound changed name, so `src/sound.rs` is as it was.
- The engine's pin moved to `ec061c2`, the first with layers, which also has saving (A115).
- The tests: a sound may last up to 2 s (the falling tree), not 1; the bell rings on under its next strike, as a bell does, but is down to a tenth before the lamps change (0.23 s of 0.33); and the blows on wood, `chop`, `bite`, `thud` and `stack`, must read as wood and not hiss: half their energy between 200 and 600 Hz, no band near half, down to a tenth within 0.1 s.

Heard by the designer on 2026-11-30: "sounds are much better. we still need to rework the cow sound for sure".

## D33. The moo is a voice, made as one and kept as a WAV file

*Replaced by D35 (2026-12-01): the moo is three recordings.*

**Decided** (2026-11-30, after D32), at the designer's word on the layered sounds: "sounds are much better. we still need to rework the cow sound for sure".

Chosen while building it, not asked:

- No layer of the engine's synthesizer is a voice: its pitched voices, `modes`, hold one pitch, and `thump` starts at full level and only falls, where a moo swells, rises, sags and wobbles. The engine's `docs/sound-design.md` says an animal wants a recording, and the engine loads a WAV file as a sound. So the moo is `assets/moo.wav`, made by `scripts/make_moo.py` as a voice is made: a source and a filter.
- The source is the cow's vocal folds, a buzz of harmonics up to 5 kHz falling by about 1/n^0.9, its pitch rising from 112 Hz to 138 Hz as the moo opens and sagging to 92 Hz, with a 5.2 Hz vibrato of 1.2%, a slow drift of jitter, and a little of the half pitch under it for the rasp of a big throat. The filter is the mouth, three formants moving from a closed, nasal "mmm" to an open "ooo-aah" and closing again: "mmmOOOOooom". Breath is noise through the same mouth, more of it at the end. 1.35 s: a swell of 0.18 s, held, a fall of 0.35 s.
- Its fundamental is thinned so the mouth carries it: the first version had half its energy under 136 Hz, which small speakers barely play. Now half lies under 348 Hz, in 283 Hz 26%, 449 Hz 25% and 566 Hz 14%, at -18.5 dB, the sfxr moo's energy.
- `[moo] vary = 1.0` in `sounds.toml`: each play at a rate within 4%, a cow a little higher or lower.
- The script is Python's standard library alone, seeded, so it writes the same bytes each run, and no part of the build: the WAV file is the asset, in git. A test holds the file to a voice: over a second, swelling, half its energy between 200 and 600 Hz, no band ringing as a note.

Turned down: a recording, which would mean finding one free to use and downloading it, and is still the way if this does not land; sfxr's saw under layers of breath, still sfxr's 8-bit voice; a moo of `modes` in notes, which steps where a voice glides.

Heard by the designer on 2026-12-01, of the moo and two versions of it: "the cow sounds like it is under a towel. very muffled". Half its energy lay under 348 Hz, and the model had left out the lips' radiation, which lifts the highs by 6 dB an octave, and had only three formants, the upper two faint.

Of five brighter versions (half under 395 to 1349 Hz), the same day: "3 could be in the right direction, but 3-5 all sounds like super low quality recordings from a $2 mic". The lips' radiation that brightened them took the low end with it, 26 dB down at 100 Hz against 1 kHz, leaving a band of mids: a cheap microphone's sound.

## D34. The bow saw and the chainsaw: halve, then halve; the best tool owned, by itself

**Decided** (2026-12-01, before M10), the designer's answers to four questions. It settles the cutting tools of design.md and D14 for M10.

- **Speeds.** The axe fells a pine in 6 chops (about 2.5 s held) and cuts at the mark in 3 bites (about 1.2 s). The bow saw cuts in about 0.6 s, half the axe's time. The chainsaw fells in about 1 s and cuts in about 0.3 s, half again. All of it is tuning.
- **Prices.** The bow saw $300, near the cow's $500, a few orders in; the chainsaw $1,200, a goal to save for.
- **When.** The chainsaw is on sale only once the bow saw is owned. D14 puts the truck between them; with no truck yet (M11), the order is looked at again when it comes.
- **Which tool.** No button picks one: each job takes the best tool owned for it. Felling is the axe's until the chainsaw; cutting is the bow saw's, then the chainsaw's. So the axe keeps felling while the bow saw is the best saw (D13).

Chosen while building it, not asked:

- A tool sets how fast a job goes, not how much of it there is: a pine still takes 6 chops and a cut 3 bites, each a stroke of the tool, and a better tool's stroke is shorter. The axe's swing is 24 steps, the bow saw's stroke 12, the chainsaw's 10 at a tree and 6 at the mark, all in `[tools]` of `tuning.toml`, which took the swing out of `[felling]`. So the ghost, the refused last chop and the notch from one side then the other work as they did. From the first press to the end of the last stroke, a cut is 72, 36 and 18 steps and a felling 144 and 60.
- The shop lists the chainsaw only once the bow saw is owned, as its last row; it is never shown greyed out. `buy` refuses it before that, though no button can ask.
- The tool is drawn only while it works, as the axe was: the bow saw a red bow over a steel blade, drawn back and then pushed on; the chainsaw yellow with a steel bar, shaking a pixel as it bites. Both are in `logger.sprites`, with the axe's six frames: down, up, side.
- Each bite is heard as its tool: `saw`, a rasp of teeth one after another (half above 2 kHz, as a saw is), and `chainsaw`, a buzz of harmonics of 175 Hz with chips flying, held 0.2 s so the cuts, a sixth of a second apart, run on into one whine. `Chopped` and `CutStruck` say which tool bit.
- What a save keeps is unchanged: the tools are among what was bought.

Turned down: modest steps (a cut in 0.8 s, a felling in 1.6 s) and near-instant tools; $200 and $800, and $400 and $1,500; the chainsaw on sale from the start, and kept off the shop until the truck; a button that cycles the tool in hand.

## D35. The moo is three recordings of a cow, one picked each time

**Decided** (2026-12-01, after D34), at the designer's word. Of the cow sounds downloaded into the engine's `out/animal-sounds` (every one free for commercial use), the agent recommended BigSoundBank's `2384_cow-moos-4`, with `2385_cow-moos-5` and `2383_cow-moos-3` behind it, and the designer said: "use all 3 and switch between them randomly so it feels more \"natural\"".

- Why these: CC0, so no credit is owed (Joseph Sardin, bigsoundbank.com, is named here and in `scripts/cut_moos.py` all the same); one moo each of about 1.5 s; recorded clean at 48 kHz, the noise 66 to 89 dB under the moo. The engine's ear (A123) put them first of the real cows against "a cow mooing", and the made moo of D33 14th of 16. Half their energy lies under about 275 Hz, over strong harmonics, where SoundBible's cows lie under 150 to 217 Hz, the muffled sound the designer heard in D33.
- Turned down: SoundBible's cows (CC-BY, owing a credit, and either low or recorded in wind), OpenGameArt's baby-animal moo (the ear's first, but likely a calf, and noisier) and its sci-fi moos (effects, the ear's last), and BigSoundBank's long takes of five and eight moos (kept in mind for more moos).
- `scripts/cut_moos.py` cuts each to its moo, keeping its end and as much of its quiet lead-in as fits in 1.9 s (every sound lasts under 2 s), fades it in over 80 ms and out over 120 ms, scales it to the made moo's energy, -18.5 dB, and writes `assets/moo_1.wav` to `moo_3.wav`, 16-bit at 48 kHz. They peak at 0.31 to 0.40. Run by hand, no part of the build; the WAV files are the assets.
- The engine cannot pick among WAV files (`vary` only plays one at another rate and level), so the game picks: `LeadTaken { moo }` carries which, from 1, and `sound::of` names `moo_1` to `moo_3` by it. `sound::moo` picks by a hash of the day and its step, as the smoke does, so it is the same every run and draws nothing from the `Rng` that draws the orders. The same moo twice running is one time in three, and then each play still differs by `vary = 1.0`, within 4% of its rate.
- A voice holds its pitch, so the engine reads each as a note (63% to 87% near 283 Hz); D33's test that no band holds 45% went with the made moo. The test now holds each to over a second, swelling (its loudest over half a second in), half its energy between 200 and 600 Hz, at -18.5 dB within half a decibel.
- `assets/moo.wav` is gone. `scripts/make_moo.py` stays, unused, with its last round of changes.

## D36. Deer, rabbits, foxes and birds wander the woods, shy of the logger

**Decided** (2026-12-01, after D35), the designer's ask and three answers: "can you add some forest animals that just wander the map to make the game feel more \"natural\"". Of four kinds offered they took all four, deer, rabbits, a fox and birds; of how they meet the logger, "shy: move away"; and of day and night, "fewer at night".

- **What they are.** Flavor, not a task: nothing is done with them, they never block the logger, the cow, a fall or a train (pillar 2, Nothing fights you), and no save keeps them; a load finds a new set.
- **Where.** On grass only, so never on the yard, the road, the pond or the rail line, which keeps them off the track without asking the train to stop for them. They walk round trunks and saplings, and over lying trunks and stumps as the logger does.
- **What they do.** Each stands a while, grazing (2 to 8 s for a deer), then wanders to a spot near it (a deer up to 8 cells, a fox 15) and stands again. Rabbits and birds move in hops.
- **Shy.** The logger within an animal's `shy` (a deer 6 cells, a rabbit 4, a fox 7, a bird 3), a blow of a tool within `loud` of the logger (10 cells; a tree's crash half again), or a passing train within 4 cells, startles it: it bolts away at its run for a second or two, turning aside from what it cannot cross, and calms down. A bird flies off in an arc instead, 14 px up at its middle, and comes down 10 cells on, or off the map if there is no grass that way. So a felling clears the animals round it before the tree comes down.
- **Night.** Deer lie down at night where they are, and stay unless startled. Birds leave at dusk, flying off the map from where they are seen and gone at once where not, and come back after dawn. Each kind has a count by day and by night (6 deer, 10 rabbits, 2 foxes and 14 birds by day; 3 foxes and no birds at night); those over it leave unseen and those under it arrive out of view, one of a kind every 10 s.
- **Looks.** Seen from the side, flipped to face left, in the palette's ramps (it is full at 32): the deer in dirt's tan with a cream tail, 14 by 13, grazing and lying; the rabbit in bark with a cream tail, 9 by 8, sitting, nibbling and hopping; the fox in barn red with a cream chest and tail tip, 14 by 8; the bird in bark with a red breast, 6 by 5, its wings beating in flight. Each casts a small shadow in the darker run. Birds in flight are drawn over the figures; the rest stand among them by the y of their feet.
- **No sound yet.** `Startled` is an event for tests and `sim`, and silent, as the train leaving is. Bird calls, a flutter on take-off or a deer's snort would want recordings, as the moo did (D35).

Chosen while building it, not asked:

- They draw from their own `Rng` (seeded from the game's seed) and their own `Ids`, so the orders' draws and the ids of trees, trunks and pieces are what they were, and every start but the new `wildlife` is as it was. `wildlife` stands the logger on grass in the clearing with one of each animal calm in view.
- Night ends a deer's wander where it stands. A sapling planted at an animal's feet moves it to the nearest grass.
- All of it is `[animals]` in `tuning.toml`.

Turned down: animals that ignore the logger, as the cow does, and curious ones that watch from a distance and run when near; the same animals through day and night.

## D37. The animals are heard: a bird's alarm, birdsong, a fox and an owl

**Decided** (2026-12-01, after D36), at the designer's word. The engine had just gained a library of recordings free to use in a game and `sound_pick.py`, which searches it, cuts the calls and orders them by the ear (the engine's A129). Asked to "compile what you think we should use", the agent searched for each animal and recommended eleven clips; the designer said "for now just use the ones you selected".

- **A bird startled** gives an alarm as it takes off: one of three blackbird "chinks" (BigSoundBank's Common blackbird 22, 16 and 15, CC0), 0.2 to 0.4 s, at -28 dB.
- **Birdsong by day:** every 6 to 16 s a bird on the ground near the view sings, one of four robins (BigSoundBank's Robin 1, 5, 2 and 7, CC0), the bird the game draws, at -32 dB.
- **A fox at dusk and at night:** every 15 to 40 s a fox near the view barks, one of two cuts of the National Park Service's Red Fox (public domain), 0.6 s, at -27 dB. The ear put a coyote's howl first; it is the wrong animal.
- **An owl at night,** never seen: every 20 to 50 s, far off, one of two tawny owls (BigSoundBank's Tawny owl 1 and 2, CC0), the "hoo-hoooo" everyone knows, at -32 dB. The ear put a long-eared owl first, a flat note of one pitch.
- **Silent:** deer, since the library's deer are rut roars and elk bugles and a startled deer snorts, which it has not; rabbits, near silent in life, the library having only one eating; and wing flaps, whose energy lies under 100 Hz, a big bird's beat that small speakers drop.

Chosen while building it, not asked:

- A sound plays as loud anywhere on the map, so a call is heard only from an animal within `heard` (48 px) of the view; the owl, which is no animal, is heard anywhere at night. A song or bark comes when its wait runs out, from an animal there picked at random, or the wait begins again.
- The event `Called { animal, voice, take }` names the call and which recording, picked from the animals' own `Rng`, so a run is the same every time and the orders' draws are untouched. `Startled` stays silent; a bird's alarm is its own `Called` beside it.
- Each clip was taken by `sound_pick.py take` at its energy, with its credit in `CREDITS.txt`, which `cargo ship` ships (none of them owes one). Three robins ran past the 2 s every sound keeps under, so `scripts/fit_clips.py` cuts them to 1.9 s with a fade. Each plays with `vary = 1.0`.
- Tests of one action's events or sounds leave the calls out (`common::no_calls`), as birdsong goes on through whatever happens: a bird by a felled tree now gives its alarm at the first chop.

Turned down: elk bugles and stag roars for the deer, a coyote for the fox, wing flaps on take-off, and a rabbit's munching.

## D38. Sounds are heard from where they are: the animals, the bell, the whistle

**Decided** (2026-12-01, after D37), at the designer's word: "so the engine just added spatial sounds, so you should be able to add that in now". The engine's A113 part 2 gives a sound a place (`Game::sound_at`) and the player an ear (`Game::ear`): a placed sound is quieter the farther it is, silent at `Game::HEARING`, 480 px, and panned to its side.

- **Placed:** an animal's call, at the animal; the crossing's bell, `TrainDue` and `Bell`, at the crossing, between its two signals; and the train's whistle, `TrainHeld`, at its nose. Each event carries its `x` and `y`, since `sound_at` is given the event alone (`sound::at`).
- **The ear** is the middle of the view, where the logger stands but at the map's edges (`animals::ear`).
- **Not placed:** everything the logger does (chops, cuts, lifts, a tree's crash, thuds, the stock, coins, purchases, refusals), the cow's moo beside them, and sleep and morning. They happen at the logger, in the middle of the view, so a place would change nothing; and a refusal is a warning, heard in the middle.
- **The owl,** never drawn, hoots from 200 to 400 px off the middle, any way (`[animals] owl`), so it is far off and to one side, quieter the farther.
- **What this replaces:** D37 heard a call only from an animal within 48 px of the view (`heard`), because every sound was as loud anywhere. Now an animal calls only within the game's hearing, and the engine makes it quieter with distance; `heard` is gone. The bell and the whistle, as loud across the map as at the crossing since D30, now fade with distance: from the yard's door the bell is quiet and to the right, and from far in the west woods it is not heard. The closed track keeps the logger safe, so a bell not heard costs nothing (pillar 2).

Chosen while building it, not asked: what is placed, the ear, and the owl's distance. The engine's default `HEARING` is kept.

## D39. The truck takes pieces, crawls off the road, and the map grows first

**Decided** (2026-12-02, before M11), the designer's answers to the truck's questions. It answers Open question 1 and settles the truck's Proposed line in design.md.

- **Loading.** "pieces only, we could maybe late game add something that lifts logs. leave full logs for cow for now". The truck carries bucked pieces, several at a time, put on it by hand as you carry them; a whole log is the cow's and sled's. A log lifter is a late purchase to think about, not planned.
- **Where it drives.** The Proposed line (fast, several pieces, a road or open ground, no ford) is taken, but "lets just make it slow on offroad not unable": fast on a road, slow off it, never kept to roads. It cannot take the ford. So the cow keeps the dense woods and the ford (D12), and the truck the long trips on roads.
- **Never stuck.** "we do need to be careful about it not getting \"stuck\" in trees". Driving off road through the woods must never leave the truck where it cannot get out (pillar 2). How is Open question 9. Candidates, for the session that builds the truck:
  - It turns in place and its box is the same either way it faces (a square of one or two cells), so it can always leave the way it came in.
  - It does not go between trees closer than it could turn in: a gap too narrow stops it, as a wall does, before it is in.
  - Out of it, the logger can always walk home, so stuck costs a walk; this alone fights the player, and is a fallback, not the answer.
  - Felling and planting already refuse what would land on or under the truck, as they do for the cow and sled (D17, D31), so nothing closes in on it while parked.
- **The map grows first.** "growing map makes sense. just document it and i will have another session start it myself". A truck needs room to be worth buying, and the homestead's 100×70 cells give it none, so the map grows (the woods beyond the clearing, a road) as its own milestone before the truck. The layout in design.md is still Proposed; that session asks the designer to confirm it, and raises that the table puts the hills over the river while the progression gives them to the truck before the bridge.

Turned down: a loader attachment and a crane at a landing, for now; a truck kept to roads and open ground.

## D40. The wider map: home in the corner, a horseshoe out, the hills on the home side

**Decided** (2026-12-02, before M11a), the designer's "Yes, record it" to the layout offered as a sketch. It settles the layout D39 left Proposed, the snag D39 names, and Open question 5.

- **The snag.** The hills are on the home side of the river, and the far bank keeps maple. The hills hold old oak, the near woods' species with longer trunks, in open stands along a road, so the truck has its ground before the bridge, as the progression says. No fifth species: the palette is full.
- **The size.** About 300×220 cells of 8: 7.5 screens across and about 10 down, 9 times the homestead's area.
- **Home in the corner.** The homestead's 100×70 cells stay as they are, the map's top-left, and the map grows east and south. Every cell keeps its place, so the tests that walk from the start and the saves made before are untouched, and the map can grow south or east again later the same way. The world's edge is already 15 cells west of the yard.
- **A horseshoe out.** East along the road over the crossing, south over the river, then west again to the rail line. The zones, in cells:
  - *Homestead and its pine*: the map's west, cols 0 to 100, down to the river: the clearing, and the south woods below the pond.
  - *Near woods*, young oak, dense: cols 100 to 180, north of the river, both sides of the road. The cow's ground.
  - *Hills*, old oak, open stands: cols 180 to 300, north of the river. The truck's ground.
  - *The river*: the whole width, about rows 118 to 126, 6 to 8 cells wide, in from the east edge and out the west.
  - *Far bank*, maple: south of the river, cols 130 to 300.
  - *Far ridge*, cedar: south of the river, cols 0 to 130, both sides of the rail line.
- **Roads.** The homestead's road east goes on to a fork near col 180, row 50. One branch is the hill road, a loop through the hills with three landings, small clearings to park, load and turn in. The other runs south to the broken bridge near col 182. Over the bridge the logging road goes south-west across the far bank to the station site, with a spur east to a cabin site. An old foot trail, too narrow for the truck, cuts from just east of the crossing through the near woods to the ford.
- **The ford beside the bridge.** The ford is near col 150, about 30 cells downstream of the bridge, so one view holds both (D6).
- **One rail line.** The line stays straight, the map's whole height, as the rail code has it. It crosses the river on a trestle, and the station site is on the same line far south, near row 180, on its east side, so the logging road reaches it without a second crossing to signal. The train that takes a load passes the homestead's crossing on its way.
- **The trestle is not a way over.** It is solid to the logger, as water is. Open, it would be a way to the far bank 35 cells from the door, nearer than the ford.
- **Far by road, near on the map.** The far ridge is straight over the river from the south woods, seen early (pillar 3), and reached only round the horseshoe.
- **Never stuck, in the layout.** The hills' trees stand in clumps with wide lanes between, and the hill road is a loop, not dead ends. This is part of Open question 9's answer, not all of it.
- **Distances** by path from the warehouse's door, on foot at 60 px/s: the crossing 55 cells, 7 s; the ford by the trail 135, 18 s; the fork 155, 21 s; the landings 200 to 280, 27 to 37 s; the bridge 230, 31 s; the station site 375, 50 s. A cow's round trip with a log is about 55 s to the ford and about 95 s to the hills. A truck at the train's 120 px/s would reach the landings in 13 to 19 s and the station site in 25; its speed is not set.

The cells are the sketch's and first guesses: the session that draws the map moves them as the ground asks, and keeps the order of the zones, the horseshoe and the corner.

Proposed with it and taken with the layout, for M11a: the whole frame is laid at once, the river as plain solid water and its far side as woods to be redone, so the train's timing and the cost of the size are met once, and M12 adds the ford, the bridge and the far side's detail. Each zone's trees get their own letter in the map, all pines until their species is built; no milestone builds oak yet.

Turned down: home in the middle of the map, which moves every cell and halves the reach; a line of zones east with a second rail line at its end, which the rail code does not have; the hills over the river with the bridge bought before the truck, which makes the two one purchase; a fifth species for the hills; a trestle the logger walks.

## D41. The truck as built: a box long the way it faces, turned only where it fits

**Built** (2026-12-02, M11b), at the designer's "start on truck (1 and 2)", on D39's answers, before the wider map (D40). It drives on the homestead as it is; the map session's roads and hills are where it is for.

- **Never stuck (Open question 9), chosen while building it, for the designer to judge.** The truck's footprint is a box that depends only on the way it faces: 24×8 px facing along x, 12×14 along y, about one middle it turns on. It turns only where the turned box fits; a turn that does not is refused, and the arrow pressed along its own line still drives it. Driving the way it came keeps the box, so every place it drove through stays open behind it: nothing solid appears there but a sapling, and planting refuses a cell under the truck or next to it (`Refusal::Truck`). Felling and putting a piece down refuse to land on it, as for the cow. So it can always go back the way it came. A test drives it 240 legs of every arrow and diagonal from the yard into the grass and trees, and after each one some arrow moves it. What is left: a ring of saplings planted round a truck, a cell off, walls it in for the four mornings until they are pines to fell.
- **Speeds.** 120 px/s off grass (the yard, the tracks, the gravel: the cell under its middle), the train's speed, 2 a step; 30 px/s on grass, the loaded walk's, 1 every other step. Both even beats (D21), and tuning (`[truck]`). D39's "slow on offroad" taken as slower than walking; 60 would be the walk's.
- **Getting in and out.** With empty hands, `a` at the truck (its box under the logger's feet or in reach) gets in; the logger sits at its middle and is not drawn, the camera following the truck. `b` gets out below it, else above, left or right, the first spot free and off the closed track, facing back at it; with none, refused. Leading the cow, the logger does not get in: the hint says to let go first.
- **The bed.** Carrying a piece, `a` at the truck loads it, up to `capacity` (6); full, refused. Driven into the drop zone, `a` unloads the bed into stock, oldest first, as much as the stock holds, and the rest stays on. The pieces show on the bed: from the side, stacked logs; from the front or behind, their cut ends. Whole logs stay the sled's.
- **The track and the train.** The closed track's gate holds the truck as it holds the logger, and the train stops short of a truck on the rails and waits.
- **The shop.** "Small truck", $800, between the bow saw ($300) and the chainsaw ($1,200), as D14 puts it; always on sale. It arrives on the map's `T` spawn in the yard, right of the door, facing east.
- **A save** keeps the pieces on its bed; a load stands it in the yard, as the cow.
- **Sounds.** `truck_start` (the starter turning it over, then an idle) getting in, `door` getting out, `bed` a piece loaded (wood on boards over steel), `stack` unloading, `refused` for a full bed and no room to get out. Made by numbers and not yet heard. No sound while it drives.

Turned down: a square box, which turns anywhere but is as wide as it is long and so either too big for the woods or smaller than the sprite both ways; a truck that never collides with trees, which would drive through them; a truck kept off grass among trees, which D39 turned down.

## D42. The wider map as built: laid out by a script round the homestead

**Built** (2026-12-02, M11a), at the designer's "update the map", on D40's layout. Three calls in it are mine, made because the bigger map forced them, and wait for the designer to judge: when the crossing closes, how many animals there are, and how an old save's ids are put right.

- **Laid out by a script.** `scripts/make_map.py`, Python's standard library alone, run by hand, writes `assets/homestead.map`: it keeps the file's header and its top-left 100×70 cells, the homestead drawn by hand, and lays out the rest from a hash of each cell, the same bytes every run. An edit to the header or the corner survives a run; an edit anywhere else does not. The map keeps its name, `homestead`.
- **What it laid.** 300×220 cells and 7,937 pines, 934 of them the homestead's. The road east, two cells of dirt like the homestead's, runs on from the corner's edge to the fork at (180, 50). The hill road is a loop from the fork round the hills, with landings, rounded clearings of dirt, at (221, 17), (284, 48) and (250, 96). The road south ends on the river's bank at (182, 121), where the bridge will be. The old foot trail is a cell of dirt from the road at col 101 to the bank at (149, 118), where the ford will be: it leaves the road 20 cells east of the crossing, not just past it, because the corner is kept as it was. The river runs the whole width, about rows 115 to 129 and 6 to 8 cells wide, wandering. Trees stay a cell off the roads and the water; along the trail they may stand right beside it.
- **The zones** wander along their borders, about five cells either way. Pine at the homestead's density round it, with meadows; young oak dense in the near woods (72% of tree cells), old oak in clumps with lanes between in the hills, maple and cedar over the river. Each zone's trees have their own letter, `t`, `o`, `O`, `m` and `c`, all `trunk + pine` until their species is built.
- **The trestle** is a kind of its own, `trestle`, solid, two cells wide under the rails, drawn as planks with the rails on them, with water either side where the ballast was. The track is still found from the map's top row, so the trestle needs nothing of the train.
- **Places by name.** The map names `fork`, `landing` (three), `bridge` and `ford` as spawns on their cells, for the game and its tests to find. M12 builds the bridge and the ford on theirs. The station site and the cabin site, on the far side, wait for M12 and later.
- **The crossing closes for its train, not for the map** (chosen while building, for the designer to judge). D28 closed the track from the bells until the train left the map, which on 70 rows was a few seconds after it passed. On 220 a train from the south would hold the crossing about 20 s, 11 of them with no train in sight, and one going south would keep it shut 11 s after it had gone by: a wait for nothing (pillar 2). Now the bells ring as long before the train reaches the crossing whichever way it runs, as long as for a train from the nearer edge, which waits off the map through `warn` seconds of them as before; a train from the far edge runs onto the map silently until it is that far off. The track opens once the train's tail is 16 px past the crossing's middle. The train's own box stays a fence until it is gone, so no one walks into it. The south train rings, enters and passes as it did. `TrainDue` now means the bells begin.
- **As many animals to a screen** (chosen while building, for the designer to judge). D36's counts were for the homestead's map; on 9 times the ground they would be 9 times as sparse. They are now 40 deer, 64 rabbits, 12 foxes (18 at night) and 90 birds, about as many to a screen of grass as before, and one of a kind under its count arrives every second rather than every 10, so the birds are back soon after dawn. A step costs about 30 µs with them, from 7.
- **An old save loads** (save version 2). The map's pines take their ids in reading order, so 300-cell rows give the homestead's pines new ones, and there are more of them: a save's grown pines, stumps, trunks and pieces would share ids with map pines. A save of version 1 was made on the 100×70 map, which is the corner, unchanged, so `save::renumber` gives each of its pines the id of the pine in the same cell now and moves every later id past the map's pines. `tests/saves/v1_homestead.json`, written by the game on the old map, loads with a felled pine, its stump and trunk, a grown pine and saplings.
- **The cost.** The per-step check counted trunk and sapling cells one lookup at a time, 1.1 ms a step on this map; it now counts them in the map's rows, 0.17 ms. `cargo test` runs in about 45 s, against 18 before, with the build about a minute.
- **Starts** `fork` and `river`, for the designer to look round: at the fork facing up the hill road, and at the bridge's site facing the river.

Turned down: drawing 66,000 cells by hand; animals kept to a ring round the logger, which come and go as they walk; the crossing closed until the train leaves the map; a trail from just east of the crossing, which would cut through the homestead's corner.

## D43. The truck at one speed, and driven on a diagonal

**Decided** (2026-12-02) by the designer, after driving it: "the truck slow down on grass feels terrible. lets remove it for now till we need it. also, it needs to be able to drive diagonally since it is really hard to drive down paths."

- **One speed.** `[truck] speed`, 120 px/s, 2 a step, on any ground; `grass_speed`, `road_speed` and `truck::on_road` are gone. D41's 30 px/s on grass was a quarter of it and slower than walking. If ground ever slows it again, a milder step (the walk's 60) is the first to try, and it would want roads worth driving to.
- **Diagonals.** Two arrows together move it on both axes at once, 2 px a step on each, as the walk does (D21). Which way it faces follows `player::facing_for` as before: a diagonal that holds the way it faces keeps it, and the box with it; otherwise the turn across is made where it fits, else it faces back along its own line. The box never changes on a diagonal, and the map slides it along what it meets, so a diagonal into a wall runs along the wall.
- **Never stuck, still.** A diagonal can slide the box sideways into a pocket as long as itself, where the straight arrows neither move it nor turn it; the diagonals move it out. The test's probe of whether it can move now tries all eight ways, and the 240-leg drive passed on 13 seeds. It does not crab: an arrow across it alone, where it cannot turn, still moves it nowhere.
- **Not yet.** The sprites are still side, front and back, so on a diagonal it shows the way it faces.

Turned down: diagonal sprites and a diagonal box, which would bring back the question of where it may turn, for a look the designer has not asked for; sliding sideways on an arrow across it, which looks like a crab.

## D44. A gravel road from the yard over the crossing

**Decided** (2026-12-02) by the designer: "a gravel path / road from the barn to the first train crossing on the right and maybe a little past that. then it can go to dirt path", and "Yes, build it" to the agent's advice to lay it now and leave roads the player lays for later.

- **Where.** Rows 48 and 49 of the homestead's corner, the road east's two rows, from the yard's edge (col 35 on row 48, 34 on row 49, where the yard ends a cell sooner) over the crossing to col 91, ten cells past the line; from col 92 it is dirt as before. It is two cells wide the whole way: 15 cells of grass on row 49, where the old road narrowed to one, are gravel now. No tree stood on any of them. The cells of the crossing beside the rails are gravel too.
- **What.** A kind of its own, `gravel`, not solid, keyed `g`, drawn `mpq cells 2`: small stones on dirt, warmer than the ballast's `op cells 4`, so the road reads apart from the track where they meet. Ranked between the warehouse's floor and the ballast, so where it meets grass a dirt shoulder shows along it. The crossing's planks are scattered beside gravel as beside dirt.
- **What it does.** Nothing yet but look and lead the way: the truck runs as fast on grass (D43), animals graze grass only, and nothing is planted on it, as on dirt. `scenarios::crossing` finds the crossing by gravel or dirt beside the rails.
- **The corner changed by hand**, as `scripts/make_map.py` allows; a run of it writes the same bytes. The test that the homestead is as it was hashes the new corner.

Turned down for now: an upgrade that lays a road to the warehouse, and roads the player lays a cell at a time from the shop, as saplings are planted, which would reuse planting's cell ahead, its refusals and its ghost. Either pays only once going off a road costs something, and D43 took that out.

## D45. A town off the west edge, and buyers who come for their orders

**Proposed** (2026-12-02). The designer's idea: "can we add a town. you maybe walk to the left and \"teleport\" to it. we could long term add quests, make you buy upgrades there, a truck from someone ect. Thoughts? orders could be people coming and picking them up from your place. so a road going out the left for trucks ect to come." The agent's thoughts and defaults, below, were offered, and the designer said "Yes, record it" to recording them as Proposed. Nothing here is built on until the designer confirms the parts a milestone uses.

- **Where.** The world's edge is 15 cells west of the yard (D40), and the map cannot grow west without moving every cell. So the town is not on the map: a road runs from the yard out the west edge, and going off it fades to the town, as sleep fades, and back. The dead edge becomes the way in and out. The road is a hand edit of the homestead's corner, as D44's gravel was.
- **What the town is.** A small place of its own, one or two screens, with no timber: shopfronts, and later people. Pillar 4, "one place, known well" (D4), holds if the map you learn is still the one map; D4 gets a line saying so when this is Decided.
- **The shop, split.** Equipment bought once (the cow, the bow saw, the chainsaw, the truck, later the tractor) moves to town, each from someone: the cow from a farmer and led home, the truck driven back down the west road. That is five or so trips in a game, each a moment. What is bought again and again or belongs to the building (saplings, the bigger warehouse) stays in the warehouse's menu (D5, D26), since a trip for every bundle of saplings is a chore. The `C` and `T` spawns in the yard stay as where a loaded game puts them.
- **Buyers collect, to look at only.** An order is filled in the warehouse's menu as now (D26). Its pieces then go to a stack by the west road, and a buyer's truck comes along the road and takes them. No deadline and nothing fails (D29, pillar 2). It is not a vehicle working for you (D3): delivery is instant today, and the train runs by itself already. Whether the pay comes at filling, as now, or when the truck leaves is the designer's to say.
- **The buyer's truck keeps the train's rule** (D28): it stops short of the logger, the cow, the sled or the logger's truck on the road and waits. A trunk lying across the road would hold it for good, so the west road blocks a fall, as the rail line does (D17).
- **Quests, later.** Named contracts from the town's people, large orders with a face, that change the town when filled: a roof, a bridge deck, a schoolhouse. This is a candidate answer to Open question 2, the end goal: the town restored with your timber.
- **The order.** First the west road, the way out and a one-screen town whose shopfronts open the shop's menu, with no townsfolk and no quests. Then the buyer's truck. Then quests, with the goal. The first slice does not lean on the river (M12) and can come before it or after.

To settle before it is built:

- Whether the engine holds two maps in one game. The game's systems take the map as an argument and the engine's assets are a list of files, so a `town.map` beside `homestead.map` looks possible; it is not checked.
- What crosses the fade with the logger: the cow on its lead, the truck they drive, a piece in their arms. The clock runs on in town; the trains, the animals and the smoke stay behind.
- The art. The palette is full at 32 colors (D40), so the town's buildings and people come from the ramps there are, and there are no people but the logger yet: townsfolk who walk are the costly part.
- Whether a save keeps that the logger is in town, or sleep stays the warehouse's alone and a load wakes at home as now (D29).

Turned down: a town on the map itself, which the west has no room for and the horseshoe (D40) leads away from; moving the whole shop to town; buyers with deadlines, or orders filled only when a buyer stands waiting, which is a timer (pillar 2, D29).

## D46. The town's first slice: on foot, three shopfronts, bought things waiting at the road's end

**Decided** (2026-12-02) by the designer: "start on this" to D45's first slice, and the agent's recommended answer to each of three questions. It settles D45's shop split and the town's place for this slice; the buyer's truck and quests stay *Proposed*.

- **On foot only.** The logger goes to town with empty hands, no cow led, not driving. Walking onto the west edge with a piece carried, a log on the sled or the cow's lead is refused, and the hint bar says why; the truck stops at the edge as at any map edge. Taking the cow or the truck along is for later.
- **What is bought waits at the road's end.** The cow and the truck bought in town stand on the homestead's side where the west road leaves the map, so the logger, coming back through, leads the cow home or drives the truck home. Nothing crosses the fade but the logger. A loaded game puts them in the yard, as before (D29).
- **Three shopfronts.** A farm sells the cow, a hardware store the bow saw and, once it is owned, the chainsaw, and a garage the truck. Each opens a menu like the warehouse's, a row an item and the money shown. The warehouse's shop keeps the bigger warehouse and saplings.
- **The town.** A second map, `town`, one screen, with a street running east to west and the road out on its east edge. `World` holds both; the logger, the camera and the drawing follow the one they are on. The fade is sleep's, shorter, and the clock runs on through it and in town, so night falls there too.

As built (2026-12-02):

- **Its own file, far west.** `assets/town.map` holds `map town`, 40x23 cells, using the kinds of `homestead.map`, which the engine shares across a game's map files; `scripts/make_map.py` never touches it. It sits at `at -2000 0`, some 1,700 px west of the homestead in the world, so everything at home that measures how near the logger is (the animals' fright and calls, the bell, the train stopping short) finds them far off without a check of its own.
- **The road round the pines.** The two rows west of the yard each hold a pine near the edge, so the road narrows to one cell at each, col 1 on row 46 and col 9 on row 47, rather than clear them: a pine taken off the map shifts the id of every pine after it, which stumps and pieces in a save carry. The truck, one cell tall across, fits through.
- **Once a push.** Walking into the edge with a burden is refused once, and again only after the arrow is let go, so a held arrow does not refuse on every step. Arriving, the logger faces into the place, so the arrow that brought them walks them on, not back.
- **Silent.** The trip has no sound of its own yet; the refusal is every refusal's.

Turned down while building: drawing the town over the homestead's map in the same place, which would have needed every system to ask where the logger is; clearing the pines in the road's way, for the ids above; outlining the shops' doors on the ground as the drop zone is, until the designer has seen the town without it.

## D47. The river: a ford at the walk's pace, the bridge paid at its sign, maple

**Decided** (2026-12-02) by the designer: "Start on M12", and the agent's recommended answer to each of four questions. It settles D6's ford, D12's ford, and maple's numbers in D15's curve; that the cow needs no feeding stays *Proposed* (D12).

- **The ford, at full pace.** Shallow cells the logger walks as they walk grass, carrying a piece or leading the cow with a log on its sled, from the start. The truck cannot take it (D39): it is held at the ford's edge. The ford is the truck's gate, as D6 has it: the far bank is reached early on foot and with the cow, and the bridge buys a truck across.
- **The bridge, paid at its sign, $2,000.** A sign stands at the broken bridge's north end; with the money, `a` there repairs it on the spot. It comes after the chainsaw ($1,200) in the order of purchases, and the logger has seen the bridge before they buy it.
- **Maple pays twice pine and weighs half again.** Orders pay $20 a meter of maple, scrap $4. A meter weighs 30 kg, so the hand lifts 2.5 m and walks slowly with anything over 1.3 m. Its trunks are 10 to 14 m, against pine's 8 to 11. The cow and the truck count for more on the far bank.
- **Maple orders once a maple piece reaches stock.** The board asks for pine until the first piece of maple comes into stock; from then on a new order is maple one time in three. A new player is never asked for wood they cannot reach.

As built (2026-12-02):

- **The map.** `scripts/make_map.py` lays the far side: the ford, kind `ford`, four columns across the river where the old foot trail meets it, with a trail on south to the logging road; the bridge, four columns on the road south, deck (`bridge`) two rows out from each bank and between them the gap (`bridge_gap`, solid, drawn as water with piles standing in it); the logging road from the bridge south-west to the station's site on the rail line's east side, with a spur east to the cabin's site, both clearings with a spawn, `station_site` and `cabin_site`; the sign's spawn, `bridge_sign`, two rows above the river west of the road; and `m` is `trunk + maple`. The new roads, clearings and the bridge's and ford's banks take 160 trees off the map and add none, 7,777 now, the first at row 117. The homestead's corner and the header are as they were but the new kinds, grounds, scatter and legend lines, which the script keeps in step.
- **Ids in reading order, whatever the species.** `trees::from_map` gives the map's trees their ids in reading order over the rows, pines and maples together, as it gave the pines alone before, so every tree above row 117 keeps its id. Those after shift down; a save made before M12 that felled trees there keeps its stumps and pieces by their cells and its trees felled by cell, and only a lying log's bark pattern, hashed from its tree's id, may change. `save::VERSION` stays 2.
- **The truck at the ford.** `World::ford` is the box round the ford's cells, found once at the start; `truck::fences` adds it to the closed track's, so the truck is held at its edge as at the track and does not turn into it. A trunk does not fall or lie in the ford or on the bridge (`felling::blocker`), so the ways over stay clear.
- **The repair.** `Item::Bridge`, at the tuning's `bridge_price`, sold by no store (`Item::store` is `None`) but bought with `shop::buy` at the sign by a fresh `a` within 14 px (`river::press`); `river::repair` sets the gap's cells to deck, and a load does it again for a save that bought it. The hint bar: "Z fix bridge $2000", or "bridge: short $500". The sign, `bridge_sign` in `world.sprites`, stands among the figures until the repair. The repair is heard as any purchase, `bought`.
- **What the board knows.** `World::known`, the species that have reached stock, learned each step by `orders::top_up`; a save keeps it (`Kept::known`), so a maple piece sold keeps maple on the board. The `Rng` is drawn once more for an order only once maple is known, so the board's draws before that are as they were.
- **Maple's look.** A round crown of the grass ramp's greens in clumps on a grey trunk of the stone ramp, two frames, its stump, shadows, and logs with grey bark and a leafy tip; on the sled and the truck's bed its bark is grey. The palette is full (D40), so nothing new.

Turned down: a ford at half pace, which lengthens every crossing with the cow; a ford on foot only, which goes against D12; the bridge in the warehouse's menu or in town, bought without being seen; maple orders from the start, which would wait unfillable, or once the cow is owned; writing the price on the sign, which the 8-px font does not fit.

## D48. Each item in a shop says what it does

**Decided** (2026-12-02) by the designer: "lets add a description to each item in the shop. so people know". A name and a price told a player nothing of what the bow saw changes, or that the cow's sled takes a whole trunk.

- **At the panel's foot, for the row picked.** Under a rule at the bottom of the menu's panel, the item picked is described in at most two lines of the 8-px font, in the dim stone of text that is not the row's point. Only the shop's tab has it, in the warehouse and at every shopfront; it stays for an item owned. `Item::about` is the text, `menu::about` wraps it to the panel's 32 columns, and `menu::lines` ends with it, so a test reads it as drawn.
- **Plain words, the tuning's numbers.** The bigger warehouse's pieces, the saplings' mornings and the truck's bed are read from the tuning, so the text follows it. The tools say what they speed up, not their seconds: the bow saw "twice as fast as the axe" at cutting, the felling still the axe's; the chainsaw both, faster than any other.
- **The bridge too.** `Item::Bridge` has its text, though it is bought at its sign and no menu lists it yet.

Turned down: a description under each row, which would fit two items to a screen; a second page or a key to open it, which the buttons are already spoken for; the exact seconds of each tool, which a player does not feel and the tuning moves.

## D49. The stump grinder, saplings chopped out, and planting by the map's spacing

**Decided** (2026-12-02) by the designer. Asked whether stumps go away: they did not, but under a sapling. "lets add a stump grinder, also, it looks like the game lets trees start right beside each other, but you have to leave space for growing. that should be consistent." Asked which way, the designer picked loosening planting over thinning the map; asked the grinder's terms: "few seconds, but make it like $1000 since it is cosmetic a bit of a money sink is ok. Also, we need to be able to remove a sapling with axe too in case someone poorly plants."

- **Planting keeps the map's spacing.** 3,837 of the map's 7,777 trees stand right beside another, while planting refused any cell next to a trunk or a sapling. The refusal `TooClose` is gone: a sapling takes any grass cell whose tree cell (2×2) is free, with no wood, cow or truck on it. One tree to a tree cell is the rule for both.
- **The stump grinder, $1,000 at the hardware store.** `Item::Grinder`, bought once, listed under the bow saw (and the chainsaw once on sale). It is a tool, `Tool::Grinder`, for one job, `Job::Grind`, with a stroke of its own (`[tools] grinder`, 0.5 s) and `[felling] stump_bites` (4) to clear a stump: about 2 s. Facing a stump in reach with nothing else at hand, a fresh press starts a bite and a held `a` keeps on; the stump's `ground` counts the bites and is kept in a save; on the last it is gone and its cell is grass. Its sprite (a red motor, a shaft and a cutting wheel) is drawn as the chainsaw's is, and each bite plays `grind`, a lower motor than the chainsaw's under a spray of chips, and startles animals as a blow does. The stump leaving plays `split`. The hint bar: "Z grind stump".
- **A sapling chopped out with the felling tool.** The axe, or the chainsaw once owned: `[felling] sapling_chops` (2). A sapling is in reach as a tree is, so the logger steps up to the one they just planted a cell ahead. It leaves grass, no stump and no wood, and the sapling is not given back. The chops are heard as chops at a tree, and the sapling leaving as `plant`. The hint bar: "Z chop sapling".
- **A fresh press starts it.** A sapling or a stump is started only on a fresh press of `a`, and a held `a` keeps on only at the same one. So the press that plants a sapling, held, never chops it, and a hold past a stump cleared does not start the next. Trees keep felling on a held `a` as before.
- **Their place among the presses.** Both take `a` only when nothing else at hand does (`felling::hands_free`): a tree, a piece, the cow, the truck, the bridge's sign or the warehouse's menu come first. Facing a sapling or a stump the grinder can take, planting is not offered.
- **A start, `grinder`.** `tree_felled` with its trunk taken away, the stump bare in reach, the grinder bought.

Turned down: thinning the map to planting's old spacing, which would take some 2,000 trees off it and renumber every tree in a save; a stump that rots away by itself, an upkeep timer (pillar 2); the grinder in the warehouse's shop, where equipment no longer is (D46); a grinder that clears at a press, which reads as nothing done; giving the sapling back when it is chopped out, which an axe does not do; chopping a sapling on a held `a`, which would chop each sapling as it is planted.

## D50. The shipped player's Esc menu, and saving still at sleep alone

**Decided** (2026-12-02) by the designer: "add a menu (clanker engine added default setup for it). simple audio control, resume, save (or we can leave that to night only if we need) and exit". Asked whether its `Save` should save at any moment, they chose sleep only.

- **The engine's menu, not the game's.** Esc in the shipped player, on the desktop and in a browser, opens the engine's menu (its A138) over the dimmed frame: `Resume`, `Sound` (the volume, a tenth at a time with left and right, Enter mutes) and `Exit` (the desktop only; a browser tab has none). The game stops while it is open, and a paused frame is no step. The game builds no menu of its own and cannot add rows to it. `cargo play`, for development, keeps Esc as quit. The engine is pinned at `9cf82b7`, past A138.
- **No `Save`.** `World` keeps `Game::SAVE_ANYWHERE` false, so the menu has no `Save` and the morning sleep brings is still the one save (D29). A load wakes the logger at home on the saved morning, so a save mid-day would load as that morning again, the day's hours given back, the board not rotated, and the piece in the logger's arms lost. `tests/save.rs` checks the flag.

Turned down: `Save` with today's save, waking at the saved day's morning, for the reasons above; a save that keeps the time of day, the logger's place (in town too), the piece carried, the cow's trail and the truck's place, so a load resumes where the save was, a larger change to `Kept` held until it is wanted; a menu of the game's own under `start`, when the engine's already has what was asked.

## D51. Trees of more shapes and two tones, and glints on the water

**Decided** (2026-12-02) by the designer: "can we add some slight tree variations so it feels more like a forest? Can we also add some movement to water?"

- **Trees.** Each species' sprite has four shapes, where it had two: a pine full, slim, broad with many tiers, or lean and ragged with its trunk showing between two tiers; a maple broad, upright, wide in two lobes on a taller trunk, or small high on a long bare trunk. Each shape comes again in a light tone, its needles or leaves a shade up their ramp (pine `f` to `g` and `e` to `f`; maple `c` to `d` and `b` to `c`), frames 4 to 7, generated once from frames 0 to 3 into `world.sprites`. A tree's shape is `h % 4` of the hash of its cell, where it was `h % 2`, so a tree keeps its parity, and the light tone is one tree in four (`LIGHT_ONE_IN`), from bits of the hash no other part of the look uses. The flip, nudge and stretch are as they were. `Look` keeps its fields, so a save's trees load with the frames they had; a planted pine takes the new looks when it grows. The palette is full at 32, so the tones are shades of the ramps there are, and the shapes stay within what `trees::hides` covers.
- **Water.** Glints, not a displacement: the engine's `Displace::Haze` shifts whole rows of a layer, which would wobble the banks and the bridge with the water. A glint is a cell's, one water cell in three (`ONE_IN`), its place, its turn of 2.5 to 5.5 s and its start from a hash of the cell, and the time from the clock (`water::time`, the steps since the first morning), so it needs no state and a save holds nothing new. It comes up as two pixels of `water_light`, widens to a crest of six with a `cream` middle and a `water_deep` trough a pixel under it, so it reads on the river's light water and its deep alike, and narrows away in 0.8 s. On the river, water that runs on along its row for 20 cells or more with its crossings (the pond is 12 at its widest), it drifts east a pixel every 4 steps as it shows and comes up 3 pixels further along each turn; on a pond it stays put. It shows only where the cells under both its ends are open water, water on all four sides, so it never lies over the muddy edge of the bank. Glints are flat rects drawn right after the tiles and before the shadows, so the shadows and the night darken them as they do the water; the town's pond has them too. `tests/water.rs` checks them.

Turned down: a haze over the water, for the banks it would wobble; animated water tiles, which the engine's ground does not have; new colors for the tones, with the palette full; a darker tone, since `e` is the bottom of the pine's ramp and the tiers' lines would merge into it; glints on the ford, whose stones and lighter water already busy it.

## D52. A map screen on Enter

**Decided** (2026-12-02) by the designer: "lets add a map which shows where you are and how there is a town over ect." Asked, they chose Enter for a full map screen that stops the world, over a minimap in a corner or both; all of the map shown from the start, over one revealed as it is walked; and the logger, the places and their things marked and named, over the logger and the town alone.

- **Enter opens it.** `start`, Enter on the keyboard, was down as pause and unused. A fresh press opens the screen and stops the world, the clock, the train and the animals, as the Esc menu does; a fresh Enter or X closes it. It opens on foot or at the wheel, in town too, and not with a menu open, asleep or on the trip to town. It makes no sound, as the warehouse's menu makes none. It is in the state (`World::overview`) and not in a save.
- **Drawn from the cells.** The homestead's map, two cells a pixel, 150 by 110 on the screen, each block the color of what reads most in it: the warehouse, the line, the bridge, its gap, the ford, water, ballast, gravel, dirt, then trees, on grass. It is the map as it is, so a wood felled thins on it and the bridge's gap closes when it is repaired. Drawn as runs of one color a row, a few thousand rects.
- **The town as a box.** The town is a map of its own far west in the world, so it is drawn at the same scale as a box west of the homestead's map, its street in line with the west road's end, and a dashed road between them.
- **The marks.** The logger is a yellow square that blinks with cream, on the map or in the town's box; Home, the warehouse, and the bridge until it is repaired are red; the fork, the three landings, the ford, the station's and the cabin's sites are grey, and all but the landings are named; the cow is cream and the truck blue, once bought. A key under the map names the marks that are not.
- **Found on the first day.** The hint bar is hidden when there is nothing to do (D25), so a player would not learn the key. On the first day, when it would be hidden, it says "Enter map"; after that it is hidden again.

Turned down: a minimap always in a corner, which covers the world on a canvas of 320 by 180; fog cleared by walking, which a save would have to keep and which hides the woods a player should see early (D40); "Enter map" in the bar every day, which would show it always.

## D53. A workshop that makes goods, sold in town

**Decided** (2026-12-03) by the designer: "lets add a woodworking shop you can buy to make different items to sell. adds more variety then just needing log sizes." Asked, they chose a lean-to on the warehouse, bought in its menu, with a Make tab, over a building of its own in the yard or a carpenter in town; holding `a` to work a good with the best cutting tool, over making it at once; goods sold in town, over selling them as they are made or craft orders on a board; the offcut-friendly set of goods; a pack the logger carries to town, over goods kept at the warehouse; and a fourth shopfront, a general store, as the buyer, over the hardware store or the farm buying them.

- **Bought at the warehouse.** `Item::Workshop`, $500 in the warehouse's shop, after saplings. Owned, a lean-to is drawn against the warehouse's west wall, a corrugated roof at the wall's top overhanging the yard by 8 px on a post, over a workbench; it changes no cell of the map, so nothing lying in the yard ends up in a wall, and the logger walks under its eave.
- **The Make tab.** Between the stock and the shop, once owned. A row a good, its pay and "ready", or "need N" pieces, or "pack full"; the foot says what it takes and how full the pack is. The menu's panel is two glyphs wider, 34 columns, so five tabs fit.
- **Making is work** (pillar 1). Holding `a` on a row works the good a stroke of the best cutting tool owned at a time (D34), each stroke heard as that tool at the mark: so many strokes a good, so a better saw makes it faster, 0.4 s a stroke with the axe, 0.2 s with the bow saw, 0.1 s with the chainsaw. Its progress is a bar in place of its status. Let go, the work waits; another row, tab, or the menu shut loses it, and nothing has left the stock. A fresh press short of wood or with the pack full is refused with the refusal's sound. The last stroke takes the first such pieces from the stock and puts the good in the pack, and with `a` still held the next is begun.
- **The goods.** Pine: a birdhouse from a 0.5 m piece, $15 in 5 strokes; a stool from 1 m and 0.5 m, $30 in 6; fence posts from two of 1.5 m, $40 in 5; a bench from two of 2 m, $60 in 8. Maple, listed once maple has reached stock (D47): a chair from two of 1 m, $70 in 8; a table from two of 2 m and one of 1 m, $150 in 12. The pays and strokes are `[workshop]` in the tuning, *chosen to be judged*; the pieces are in `src/workshop.rs`. Short pieces that sell as scrap for a few dollars become worth several times as much, and the 2 m pieces an order also asks for a little more, for the walk to town.
- **The pack.** Made goods go into the logger's pack, 6 at most, which weighs nothing, is kept in a save and is no burden on the trip: the logger walks to town with it, hands otherwise empty (D46).
- **The general store.** A fourth shopfront at the east end of the town's street, a green roof, wooden siding and goods in its windows, its sign "GOODS". Its one tab, "We buy", lists the goods in the pack by kind with their pay, and `a` sells one, with the coin's sound.

Turned down: a building of its own in the yard, which needs cells cut out of the hand-drawn homestead and its own door; a carpenter in town, which means carrying wood there; goods made at a press, which leaves the work to the shop; goods paid for as they are made, which makes the trip to town pointless, and craft orders on a board, more to build than this slice needs; the goods kept at the warehouse and sold from a list; the hardware store or the farm buying them; the lean-to's cells made solid at the purchase, when a trunk, the cow or the truck could be on them.

## D54. The town's people, homes and square

**Decided** (2026-12-03) by the designer: "lets build out the town more. add people and homes ect. long term i want more "quests" and delivering of goods. for now though just start with people and homes. add a town square ect". Asked, they chose the town two screens wide, over two by two screens or one screen taller; townsfolk who keep a day and talk, over people who only wander, with talk or without; five people in four homes, over three in three or eight in six; and on the square a notice board, a well, benches and lamps, and an old shade tree, all four.

- **Two screens wide.** The town's map is 80 by 23 cells, where it was 40 by 23: the shop street keeps its cells on the east half, shifted 40 columns, so the logger still comes in by the general store and leaves by the east edge, and the street runs on west through the square. The camera follows in town as at home. The map screen's town box is twice as wide and still fits west of the homestead's map.
- **The square.** In the middle of the west half, 14 cells by 16, paved, the street crossing it. Two kinds join the map's header: `paving`, flagstones drawn by a `ground` line ranked right after gravel so their edges meet the street's with no other ground between, and `fixture`, solid and paved alike, under what stands on the square. On it: an old shade tree, a broad crown of leaves on a trunk two cells wide, drawn and never felled, so not a `Tree`; three benches; the well, two cells by two; the notice board; and a lamp at each corner, lit from dusk to dawn as the warehouse's windows are. Each is a sprite at a spawn, drawn among the figures by the y of its foot, its shadow the sprite darkened.
- **Four homes.** Two each side of the square, one north and one south of the street, each a footprint of building 5 cells by 3 and a sprite of 40 by 40, a frame each: a stone roof on red walls, a red roof on blue, a green roof on yellow, and a log house. The front, with the door in its middle, faces south as every building's does, so the two south of the street are reached by a dirt path round their side. Their windows are lit at night while someone is in.
- **Five people.** Mabel and Otto, who share the red home, June, Hank and Rosa, each drawn as the logger is, 8 by 14 in the same frames and a sitting frame, in their own hair, skin and clothes, the palette being full, from one body by `scripts/make_folk.py`. Each keeps a day, a list of spots from times in the day: at home at morning, out in turn to a bench, the shade, the well, the board, the pond, or before a shopfront's window, and home at dusk, in through the door and out of sight; no two are bound for one spot at once. Each morning, slept or not, all are at home. They walk the town's cells by the shortest way round what is solid, found again each time they set off, at 30 px a second, half the logger's walk. On a bench they sit.
- **In each other's way.** The logger walks into no one: a person's feet's box gates the logger's walk as the closed track does (D28). A person whose next pixel would walk into the logger waits, and after a second goes round them, by a way that keeps off the logger's cells, if there is one; so a logger standing in the street never stops the town. People pass through one another, which is rare on the routes they keep and never stops anyone.
- **Talk.** Facing someone out of doors, near, a fresh `a` opens a box over the hint bar with their name and a line, and they stop and face the logger; `a` or `b` closes it, and the logger stands while it is open. Each has four lines, about the town, its people and the homestead, some of them a want that a quest could take up later (Mabel's fence, June's birdhouses); the next talk is the next line, and the day starts each on another. A shopfront's door is `a`'s first, before a person beside it. A word has a sound of its own, two soft notes and a breath.
- **The notice board.** Read the same way, facing it from below: blank for now, "the town's asks will go up here". It is where quests will be posted, and its sound is a page lifted.
- **Not saved.** The town is not in a save (D46), and a load wakes at home on a morning, when everyone in town is at home too.

Turned down: houses the logger can enter, which need maps of their own; people who only wander, since a day gives the town a rhythm the logger sees on each trip; people bumping and waiting for each other, which can lock two in a lane; a schedule in the tuning, which is content and lives with the lines in `src/folk.rs`; the old tree as a maple of the woods' size, too small for a square's landmark; homes facing north onto the street from the south, which needs sprites of their backs.

## D55. Quests: the townsfolk's asks on the notice board

**Decided** (2026-12-03) by the designer: "begin building a quest system. maybe start a different chat that gives each player a personality if that makes sense. we can use those to help with building quests once it is made". Asked, they chose asks posted on the notice board, over asks given in person or both; workshop goods as what is asked for this slice, over logs too; the goods handed to the person, over at their door or at the board; and for rewards "all of these are good options depending on the quest": money, a change in the town, a thank-you line, and asks that unlock the next.

- **The board.** Facing the notice board, a fresh `a` opens its menu (`Store::Board`, one tab, `Tab::Asks`), as a shopfront's opens at its door, with the sound of a page. A row an ask: who asks, the goods and how many, the pay, and once taken how many of the goods the pack holds, or "ready". The ask picked has its giver's note at the foot. `a` takes it; three may be taken at once, and a fourth is refused with the refusal's sound. An ask taken stays on the board until done.
- **What is asked.** The workshop's goods (D53), made at home and carried to town in the pack, so the trip stays on foot with empty hands (D46). Logs would need the town to take wood, a change of its own, later.
- **Handed to the person.** Talking to the one who asked, wherever their day has them (D54), with all the goods in the pack, they take them: paid at once, more than the general store's price, with a sound of three rising notes, and the talk box has their thanks. Short of the goods, they say what they still hope for. Someone with no ask taken says their next line, whatever the pack holds; the hint bar says "Z give" when talking would hand goods over.
- **Rewards, by the ask.** Each pays; each adds a line to its giver's talk, remembering it; some change the town, drawn from then on (`Change`): a picket fence round the rose bed by Mabel and Otto's home, birdhouses on poles either side of June's. The rose bed and the birdhouses' beds are cells of a new solid kind, `bed`, there from the start, so nothing walks where they will stand. Some follow another (`after`): Otto's stools are posted once Mabel's fence is up. An ask for maple goods is posted once maple has reached stock, when the workshop makes them.
- **The first asks.** Mabel's 3 fence posts, $160; June's 2 birdhouses, $45; Rosa's bench, $90; Otto's 2 stools, $80, after Mabel's; Hank's maple chair, $120. Their words come from the lines the townsfolk already had; they are to be rewritten from the character sheet a separate session is writing with the designer (`docs/townsfolk.md`). The asks are content in `src/quests.rs`, as the townsfolk's lines are in `src/folk.rs`.
- **Kept.** What is taken and done is in the save (`Kept::quests`, with a default, so an older save loads with none). The town's changes follow from what is done, so a load draws them again.

Turned down: asks given in person, kept for later bigger asks; logs in this slice; handing goods in at a door or the board, which leaves the people out; asks with deadlines or that fail, against the game's pace (pillar 1); the pays in the tuning, when each belongs with its ask's words.

## D56. Heavy equipment: a barn built of your timber, the tractor and its attachments

**Decided** (2026-12-03) by the designer: "lets add some "heavy equipment" aka tractors, trailers, attachments ect. maybe you first have to build another building (large object) to house them in first". The agent proposed a barn built in timber, the tractor bought only once it stands, and attachments swapped at the barn, in three milestones; the designer said "write it up and start m13a", taking the proposal's answers: the barn costs timber as well as money; it stands on a fixed lot; a processor head will cut to length (Open question 3); the tractor cannot take the ford; and this comes before the town's buyer's truck. (D55 is the town's quests, built at the same time in another session.)

- **The barn, built of your own timber.** Bought in the warehouse's menu, as the workshop is (D53): $1,500 and 8 pieces of 4 m pine from stock, taken as an order takes them. It stands on a fixed lot east of the woodpile, its footprint 6 cells by 4, placed from the warehouse's spawn as the drop zone and the woodpile are, so the one map stays known (pillar 4) and no placing is built. Bought, the lot is a building site at once, solid, and the barn stands the next morning, slept or not. A stump on the lot is cleared; the cow, its sled, the truck, a trunk, a piece or a sapling on it refuses the purchase out loud. Short of the pine, it is refused as an order short is. A save, made at a morning, always finds it built, and a load raises it again from what was bought.
- **The tractor needs the barn.** The garage lists it, $3,000, only once the barn stands. Bought, it waits at the west road's end past the truck's spot, to be driven home, and a load stands it on the barn's apron, below its door.
- **Driven as the truck is.** In with `a`, out with `b`; its box long the way it faces, turning only where it fits, so it never gets stuck (D41); held off the closed track, and the train waits for it. It goes at the walk's pace, 60 px/s, slow and heavy where the truck is fast. It cannot take the ford, so the cow keeps the far bank until the bridge (D13).
- **Attachments, swapped at the barn.** The tractor carries one at a time, chosen at the barn's door, so each trip is a choice and the barn earns its place: the felling head (M13a), the trailer (M13b), the grapple and the processor (M13c). Each is something you steer and trigger (D3).
- **The felling head (M13a).** Facing a standing tree from the tractor, the same ghost shows where it will fall, the way the tractor faces. Holding `a` grips and fells it in 0.5 s, against the chainsaw's 1 s; let go early and it lets go. A blocked fall is refused as on foot. It fells pine and maple, and leaves saplings, stumps and cutting to the logger on foot. Till the trailer, it is the only attachment, so there is nothing to swap yet.
- **The trailer (M13b).** Towed, following the tractor's path and colliding with nothing (D2, D27), it carries several whole trunks, the sled scaled up.
- **The grapple and the processor (M13c).** The grapple lifts a trunk or a piece onto the trailer or the truck, the log lifter D39 left for later. The processor cuts to length: you still slide the mark and press `a`, but the cut is near-instant, so the choice stays yours and only the waiting goes (Open question 3).

Turned down: a barn placed anywhere, which needs a placing ghost and can wall in the yard; a barn bought with money alone, which misses building something of your own timber, a first taste of the goal (Open question 2); the tractor taking the ford, which would leave the cow nothing; attachments that work on their own (D3); one milestone for all of it.

## D57. The townsfolk's chains of asks, from their character sheet

**Decided** (2026-12-03) by the designer: "Yes, rewrite them", the quests and the townsfolk's lines from `docs/townsfolk.md`, the sheet a separate session wrote with them, which they took as drafted. Asked, they chose that an ask for logs is filled from the warehouse's stock when the logger talks to the one who asked in town, over filling it in the warehouse's menu or leaving logs out; and a weekly market for Rosa's last ask, over the stalls alone or later.

- **Five chains, fourteen asks.** Each person's asks are the sheet's, each posted once the one before it is done: Mabel's kneeling stool ($45) then three fence posts ($180); Otto's bench by the roses, on the quiet ($90), then a 5 m pine post and $200 toward the square's clock face ($75), then two maple chairs for the porch ($210); June's birdhouse for her window ($25), then four, one by every door ($90), then six stools for lessons under the old tree ($270); Hank's stool by the pond ($45), then four 3 m pine logs for a jetty ($180), then two 4 m maple logs for a boat ($240); Rosa's fourth bench ($90), then six 2 m pine logs for two stalls' frames ($180), then two maple tables ($450). Each pays about half again the general store's price for the goods or an order's for the logs (`Quest::pay`, *chosen to be judged*). The maple ones are posted once maple has reached stock (D47). D55's five first asks are gone; nothing was saved with them.
- **Logs from stock.** The logger can't carry wood to town (D46), so an ask for logs (`Want::Logs`, a species and a length in half meters) counts the warehouse's stock, as an order does, and talking to the one who asked takes them from it: the town fetches them. The board's row says "4 pine 3m" and, once taken, how many stock holds.
- **Money toward the town.** Otto's clock asks $200 for its face (`Quest::fee`) with the post: ready only with the money in hand, it leaves the money as the pay comes in, $125 out in all. The town paying for a thing of its own with the logger's help, the sheet's third kind of ask.
- **Lines.** Each person has the sheet's eight lines; a line that hints at an ask (`Who::lines` pairs each with its ask) gives way, once the ask is done, to the line remembering it (D55).
- **The marks they leave.** Every ask done puts something in the town (`town::changes`), on cells marked on the town's map that become solid then (a new kind `prop` over grass, its tile nothing so the grass shows, and `fixture` over paving) or walkable over water (`jetty`, planked as the bridge is): a stool by the roses and their fence; Otto's bench behind them, the clock on its post on the square, its hands at the hour (`clock::hour`: morning at six, dusk at six in the evening), and two maple chairs by the red home; a birdhouse on June's wall by her window, one by every door, a bird on one some mornings, and a ring of six stools round the old tree; Hank's stool on the bank, the jetty's deck out into the pond and the rowboat tied at it; Rosa's fourth bench and the stalls' bare frames. A cell under the logger or anyone out waits until they step off it (`town::reshape`, each step and on a load), and whoever's way crosses a cell made solid finds another. The D55 birdhouses' beds are gone; June's birdhouses hang on the homes' walls, drawn with their home.
- **Their days.** What is done changes the days (`folk::day`): June teaches among her stools in the morning; Otto checks the clock where he went to the well; Hank sits on his stool, then fishes from the jetty's end, and one morning in three (by a hash of the day) rows out in the boat, drawn in it out on the pond, where no one talks to him; he spends the afternoon on Rosa's bench; Mabel sits on Otto's bench on her way home, and the two of them on their porch chairs at dusk, in by 645 s. No two are bound for one spot at once on any kind of day.
- **Market day.** Rosa's tables done, the market comes the next morning and every seventh day after (`quests::market_day`, `Quests::market_from`): the stalls are dressed under striped awnings, everyone spends the day on the square by their own market day (`Who::market`), each says a line of it first, and the general store pays half again for goods (`workshop::price`).
- **Kept.** The asks taken and done and the market's first day are in the save; a load reshapes the town from what is done.

Turned down: the logs handed over at the warehouse, which leaves the person out; asks for logs replaced with goods; the stalls alone without a market day, or the market later; a market day that moves the clock or the trains; birds on the square, which would want the animals in town (D46), so a bird on a birdhouse stands in for them.

## D58. The trailer and its winch

**Decided** (2026-12-03) by the designer, at "build 13b". Asked how a trunk gets onto the trailer before the grapple (M13c), they said a whole trunk is too heavy to lift, the cow drags it, and asked whether a winch should pick it up as the tractor drives past or an attachment should lift it with the trailer unhitched. The agent proposed a winch on the trailer itself, and they chose it. They also took the agent's answers on the rest: trunks off at the drop zone into stock or rolled off by hand, the trailer sold at the garage and swapped on at the barn's apron, and three trunks.

- **Bought and kept at the barn.** The garage sells the trailer once the tractor is owned, $1,000 (*a first guess*). Bought, it stands in the barn: nothing waits at the road's end.
- **Swapped on the apron.** Driving the tractor with the apron's cell under its footprint, a fresh `a` swaps what it carries, the felling head for the trailer or back. A loaded trailer is not unhitched: it is refused out loud. While the trailer is on, the tractor has no head, and `a` is the winch's.
- **A log trailer of two bunks.** A front bunk on the drawbar and a rear bunk on its own wheels, joined by a reach pole, the logs lying across both, as a pole trailer carries logs. Added after the designer saw the first trailer, one small bed with the logs hanging back off it a fifth on and the rest dragging, and asked for it to look like a long trailer; the agent proposed the two bunks and they chose it.
- **Towed on the tractor's path** (D2, D27). Both bunks follow the trail of the tractor's middle, colliding with nothing, as the sled follows the logger's feet: the front `gap` pixels behind it (20), the rear `span` behind that (28). A bunk's box is no wider or longer than the tractor's, every way, so standing on the tractor's path it is always on open ground, and the trailer never snags; only the pole and the logs swing across a turn, and a tractor that doubles back on its path folds the trailer back along it. Hitched where the ground behind is not open, the bunks stand closer, as far back as it is, and spread out as it drives. Its parts, both bunks and the path between them, block a fall, a piece put down and a sapling, and the train waits for them.
- **The winch.** From the seat, with a trunk or a piece lying beside the trailer (`reach` of its box), holding `a` winches it on in `winch_steps` (1 s), the tractor standing still; let go early and it lets go. Up to `capacity` (3) logs, whole or bucked; a fourth is refused. The logs lie straight from the front bunk toward the rear: one longer than the pole from `LEAD` (4 px) ahead of the front bunk, out past the rear; a shorter one centered between them.
- **Off.** With the trailer or the tractor in the drop zone, a fresh `a` from the seat puts the logs into stock, as many as the stock holds, the oldest first, as the truck unloads. On foot, with empty hands and the cow not led, facing the trailer, `b` rolls the last log off beside it: from the cell under the logger's feet, or the one behind them where that would lie on the trailer, along the trailer's way, toward its back, where a ghost shows it will lie, refused where a put-down would be. So a trunk brought home whole can be bucked in the yard.
- **Kept.** A save keeps whether the trailer is on and what is on it; a load stands the tractor on its apron with the trailer behind it.

Turned down: a single long trailer, rigid, which cuts inside a turn, would need its own collision and could get stuck where the tractor did not; a longer sprite on the small box, which would pass over trees and stumps on every turn; a grapple to load the trailer, which with one attachment at a time means unhitching it, and leaves it of no use until M13c; loading by hand from the ground, which a whole trunk is too heavy for (D23, D27); a trailer that unloads only into stock, which leaves a whole trunk no way to be bucked at home.

## D59. Driving the truck to town, on rails

**Decided** (2026-12-03), at the designer's "you can go ahead and start for now. just make sure other tractors ect can't go into town", after two rounds recorded as Proposed. The designer's idea: "i think long term you need to be able to drive in at least the truck. maybe we "lock down" driving to a simplified version where you have to stay on the road? like what if you drive it out of your farm, it shows the map of the town, you can click any house or shop, it drives there auto (no manual). then once you get there it is "parked" with you out. you can then "unload" if you sell or complete a quest at that location. then when you get back in, the map comes back up and you select it again or select go home." The agent's thoughts, below, were offered, and the designer said "Yes, record it" to recording them as Proposed. It would answer, for the truck, Open question 10's "whether the cow and the truck later cross to town with you"; the cow and the tractor stay at home. The designer then said to start, with the tractor kept out of town; what was built follows the two lists below.

- **Why on rails.** Steered freely, the truck would need its own way round the townsfolk, who walk round the logger (D54), the square's paving and fixtures, and the solid marks the asks done put there (D57). A truck that drives itself along a fixed lane has none of that to solve.
- **Out the west road.** Driving into the west road's end, which today stops the truck as any map edge does (D46), fades to the town and opens a picker of its stops. Choosing Home from the picker fades back to the road's end on the homestead's side, where driving is by hand again, as now.
- **The picker uses the buttons.** It is a town version of the map screen (D52): left and right step through the marked stops, `a` goes, `b` stays. The mouse is not read (`Game::POINTER` is false), and every menu so far works with the buttons alone; a click could be added later.
- **The drive is seen.** A few seconds along the lane, the camera following, no control; it stops short of anyone in its way and waits, as the train does (D28). A fade from stop to stop is the simpler choice and the fallback.
- **Stops.** The town map gains a lane and a stop at the curb for each place: the four shopfronts, the four homes, perhaps the square. The homes stand round the paved square, so the lane runs along its edge. This map edit is the bulk of the work.
- **Parked, the logger out.** At a stop the truck is parked, its cells solid, and the townsfolk walk round it as they walk round the logger. The logger is on foot as now: the shops, the talk, the board. Getting back in brings the picker up again. While it is parked in town, walking out the east edge on foot is refused once a push, as a burden is (D46), and the hint bar says "Drive home".
- **Unloading.** Each stop has a drop spot, as the warehouse's door does (D24): the bed's pieces are unloaded there, not handed to a person, since the townsfolk are away at their spots by day. Perhaps the one who asked walks over and takes them.
- **Kept.** Sleep is at the warehouse, so a save always has the truck at home (D29); nothing new is saved.

What the truck brings to town was then put to the designer, with the candidates: log asks delivered on the bed, goods on the bed beyond the pack's six, a buyer in town for logs. They said: "i think it brings logs, chairs, ect. we remove the player from carrying those out", and offered, for before the truck, jobs that pay less and are picked up by a townsperson with a moving truck, or carrying at most one chair at a time on foot. The agent recommended the second and holding off the first, and the designer said "Yes, record it":

- **The truck brings loads.** Logs and goods together, on the bed, to the town's stops: the asks' logs and goods to the asker's stop, goods to the general store. The bed holds six pieces today, no more than the pack held, so a good may take less room on it than a log; the bed's size is to settle.
- **On foot, one thing in the arms.** The pack goes away. The logger carries a log piece or a good in their arms as a piece is carried now (D23), one at a time and slower when heavy, and may walk to town with it: the west edge no longer refuses a carried thing, only a cow led (D46). Small goods stack in the arms, say three birdhouses or two stools; chairs, benches and tables go one at a time. Six chairs on foot is six walks, so the early game works without the truck and the truck is felt when it comes.
- **Goods into stock.** A good made goes into the warehouse's stock beside the logs, not into a pack (D53). A save made with goods in the pack puts them in stock on load.
- **Taking out of stock.** New: on foot, the warehouse's menu puts one log or good, or a stack of small goods, in the arms; with the truck at the door, it loads the bed from stock. This is the largest new piece.
- **Log asks delivered.** A log ask's pieces are brought, in the arms or on the bed, and handed over or unloaded at the asker's stop, no longer taken from stock when the logger talks to them. This changes D57.
- **The general store** buys what is brought: one in the arms, or a truckload at its stop.

Also to settle: the bed's size for goods; which goods stack and how many; whether the one who asked comes to the truck; whether the square is a stop; and where this falls among the milestones. The agent's lean is after M13b and M13c, as the town's next slice.

Turned down for now: the truck steered by hand in town, for the reasons above; the picker worked by the mouse alone; the pack kept beside the truck; jobs picked up at the homestead by a townsperson's moving truck for less pay, which is a third way to deliver that undercuts the truck, leaves the person out of the hand-over as D57 turned down, and is a second vehicle driving itself before the truck reaches town (it may come back as D45's buyers, or with the rail station).

**As built** (2026-12-03), on branch `d59-truck-to-town`, with these settled by the agent where the lists left them open, for the designer to judge in play:

- **The picker is the truck's menu.** In town the truck has a menu of two tabs, worked with the buttons as every menu is: Drive, a row a stop from east to west (the general store, the garage, the hardware store, the farm, June's, Rosa's, the square, Hank's, Mabel and Otto's) and Home, and Bed, a row a load. Coming in at the wheel opens Drive; `a` sets off; `b` gets out where the truck stands. A map-like picker of the town was not needed for nine stops on one street.
- **The lane is the street.** The town's street, row 13 of `town.map`, is the lane, a spawn a stop (`stop_*`) and `truck_in` at its east end; the homes north of the street are got out of on the north side and those south of it on the south. The truck drives a pixel at a time at its own speed, the camera following, and waits while anyone stands in its next box. It is drawn with its shadow among the town's figures, solid to the logger, and the townsfolk route round it.
- **No drop spot: the Bed tab unloads.** At the stop of the one who asked, a load their ask wants is handed over from the Bed tab, and they say so in the talk box as if come to the door; elsewhere a load is taken into the arms, a piece too heavy to lift refused. In the driver's seat the Bed tab shows the loads and unloads none. At the general store's stop, its menu sells goods off the bed as from the arms.
- **The shelf.** Goods made go onto a shelf in the warehouse, 12 at most (`[workshop] shelf`), apart from the wood's stock and its capacity, rather than into the wood's stock. A save made with goods in the pack loads them onto the shelf.
- **Stock and Scrap.** The warehouse's Stock tab lists the wood with each kind's weight and the shelf's goods with how many go at a time, and `a` takes one out: into the arms on foot, onto the bed with the truck at the door (its box over the drop zone's top row). The old Stock tab, selling wood as scrap, is now Scrap. In the arms, a good goes back on the shelf with `a` in the zone, onto the truck's bed with `a` at it, and is never set down: `b` is refused.
- **Armfuls.** Birdhouses and fence posts go three at a time, stools two, benches, chairs and tables one. An armful is one load of the bed's six.
- **Asks take what is brought.** An ask takes what is in the arms, or on the bed at the asker's stop, as much as it still wants, and thanks with a count ("That's 2 of 3") until the last, which is paid; Otto's clock's money is taken with the last. Otto's 5 m post and Hank's 4 m maple are over the 80 kg a logger lifts, so they wait for the truck.
- **Only the truck.** The tractor driven into the west road's end is refused ("tractor stays home"), and its box is too tall for the cell the road's end leaves between its pines anyway; the cow led is refused as before. On foot, a piece or an armful crosses to town.
- **Kept.** The goods on the truck's bed are kept in a save with its pieces; the truck is always at home in one, since sleep is at the warehouse.

## D60. The grapple, the processor, and swapping at the barn

**Decided** (2026-12-03) by the designer, at "build 13c". D56 had the grapple lift logs "onto the trailer or the truck", but the trailer's own winch (D58) does that for it, and one attachment at a time means the two are never on together. Asked, the designer took each of the agent's proposals: the grapple carries any log; `a` on the apron cycles the attachments; both sold at the garage, $1,500 and $2,000; the processor cuts in a quarter second, and only cuts.

- **The grapple carries any log.** From the seat, a fresh `a` at a log lying in front of the tractor (`grapple::REACH`, a cell deep) takes it in the jaws: any log, whole trunks too, at no weight limit. The tractor drives with it held out ahead, raised, colliding with nothing, as a piece carried by hand does. Another fresh `a` lets it go: into stock in the drop zone, as the logger delivers; onto the truck's bed with the truck in reach, a piece no longer than the bed (`bed_half_meters`, 6 m: no whole trunk), up to its capacity; or down on the ground ahead, the way the tractor faces, from the cell under its nose, where a ghost shows it will lie, refused where a put-down would be. So heavy wood moves and stacks without the cow, and the truck takes pieces too heavy to lift by hand.
- **The processor cuts, and only cuts.** From the seat, a fresh `a` at a log in front of the tractor opens cut mode on it (`bucking::Cut`), the mark at the half meter nearest the tractor's nose. The tractor holds still; the arrows slide the mark as on foot; `a` held saws through in `saw_steps`, 15 steps, a quarter second, and let go sooner starts again; `b` closes it, and `b` again gets out. The choice of where to cut stays the logger's and only the waiting goes (Open question 3). It does not fell, so the felling head or a saw still fells. The lengths shown lie on the far side of the log from the tractor.
- **Swapping at the barn.** On the apron, a fresh `a` puts on the next attachment owned, in the order head, trailer, grapple, processor, back to the head; the hint bar names it ("Z grapple on"). Refused out loud while the trailer is loaded or the grapple holds a log ("unload to swap", "let go to swap").
- **Bought and kept at the barn.** The garage sells the grapple for $1,500 and the processor for $2,000 (*first guesses*) once the tractor is owned; bought, they are kept in the barn.
- **Kept.** A save keeps the attachment on and the log in the grapple's jaws; a load stands the tractor on its apron with them. An older save, with no attachment kept, has the head on.

Turned down: the grapple only loading the truck, which leaves it idle most of the time; no grapple at all, since the winch already lifts; a menu at the barn to pick an attachment, which four don't need; the processor felling too, as a harvester head does, which would leave the felling head nothing; an instant cut with no wait at all, where the quarter second lets a press be heard as a saw.

## D61. Maple pays four times pine, and the board keeps orders of each

**Decided** (2026-12-03) by the designer, at "maple needs to be more \"valuable\". lots of time getting it for little extra pay. also, we need maple and pine orders to be 3 of each so you can do either not randomally swapping between". D47 paid maple twice pine for a wood across the river, half again as heavy, so 2.5 m is the most lifted by hand; the trip there and back took far longer than twice a pine's. And a new order turned maple one time in three, so the board swung between woods at random: a load of maple brought home could find no maple order, or pine logs in stock lose their rows to maple.

- **The pay.** An order pays $40 a meter of maple (was $20), four times pine's $10, and maple scrap is $8 a meter (was $4), still a fifth. A 12 m maple trunk is $480 on the board against a 12 m pine's $120. The maple goods and the asks for them follow in D62.
- **The board.** It holds `slots` orders of each species it knows: 3 of pine always, and from the step a maple piece first reaches stock, 3 of maple under them. A filled order, or the morning's oldest, is replaced by one of its own species, of a length no other order of that species asks for. A save's board of mixed rows is brought to 3 of each, pine's first, keeping the first of each. `maple_one_in` is gone.
- Pine boards are drawn as before, the `Rng` drawn the same, so a game that has not yet found maple is unchanged.

Turned down: a separate board for each wood, which the menu's one Orders tab does not need; more maple slots than pine, when the ask was for either to be there.

## D62. Goods pay two and a half times their wood

**Decided** (2026-12-03) by the designer, at "making goods is not worth the extra effort for the money you get. lets up the value possibly", then "Yes, set them". D53's pays made goods worth 1.3 to 1.5 times what their wood would earn as an order, a meter for a meter, while an order is filled at the door and refilled at once, so the board is a sink with no end and no trip. The extra cuts, the work, the shelf, the armfuls and the trip to town were paid almost nothing.

- **The rule.** A good pays about two and a half times what its wood would as an order; a birdhouse's half meter, otherwise scrap, a little more. Pine at $10 a meter: a birdhouse $25 (was $15), a stool $45 ($30), fence posts $75 ($40), a bench $100 ($60). Maple at the $40 a meter of the uncommitted maple change in the working tree (D61): a chair $200 ($120 there, $70 in D53), a table $500 ($300, $150). `[workshop]` in the tuning.
- **What a trip is worth.** Six benches on the truck bring $600 where their wood is $240 on the board; a shelf of twelve fence posts, four armfuls, $900 against $360. Market day pays half again. Beside the tractor's $3,000, a good trip moves toward it without making it trivial.
- **The asks follow.** Each pays half again the store's price for its goods (D57), rounded to $5: Mabel's kneeling stool $70, her three fence posts $340; Otto's bench $150, his two chairs $600; June's birdhouse $40, her four $150, her six stools $405; Hank's stool $70; Rosa's bench $150, her two tables $1,500. The asks for logs keep their pays, being an order's and not the store's.

Turned down: making the trip cheaper instead, with a bigger shelf, bigger armfuls or more of the bed's loads, which leaves goods worth little more than their wood; lowering what orders pay, which would slow everything before the workshop.

## D63. Animals cross dirt and gravel

**Decided** (2026-12-03) by the designer, at "animals cant walk over dirt or gravel. they get stuck. they should be allowed to walk over it to another dirt section ect". D36 kept every animal to grass, and an animal set off only for a spot it could reach straight with grass all the way, so the roads, the yard and the trails cut the woods into islands: an animal in a narrow strip of grass between a road and the trees, or a small patch inside a loop, had nowhere to go and stood there.

- **The rule.** An animal walks and stands on grass, dirt and gravel (`animals::GROUND`), so it crosses a road, a trail or the yard to the grass beyond, and may graze on them a while. Never the pond, the river, the ford, the rail line, a building, a trunk or a sapling, as before.
- **They arrive on grass.** At the start and when one comes back out of view, an animal appears only on grass (`animals::arrival`), so they still come from the woods rather than out of the road.
- They still never block anything, so one on the road or in the yard is in no one's way.

Turned down: letting them only cross and never stop on dirt or gravel, which would need a walk that knows its end from its way for a difference hard to see; the ford and the bridge, which the designer did not ask for.

## D64. A front and a rear on the tractor, Shift for the rear, and the tractor's stump grinder

**Decided** (2026-12-03) by the designer, at "can we add a stump grinder for the tractor as well? a rear attachment would be nice. lets do a front and rear for everything so you can have more versitile options with the tractor. maybe on getting to the barn have a slightly larger \"box\" to allow interacting with it. lets also up the logs on the tractor trailer to 4". D56 and D60 had one attachment on at a time, so the trailer took the head's place and nothing could be done with the trailer behind but winch. Asked, the designer chose any attachment on either end, the trailer behind only; a key of its own for the rear, F or E, and, told the engine passes a game only Shift, Ctrl and the digits besides its seven buttons, Shift; the grapple not loading the trailer; and the grinder at $1,500, half a second.

- **Two ends.** The tractor carries an attachment on its front and one on its rear, or none: the felling head, the grapple, the processor and the grinder on either, the trailer, being towed, behind only, and no attachment on both. Each works the way its end faces: the head on the rear fells a tree behind away from the tractor's back, the grapple there carries a log out behind, the processor there cuts a log lying behind.
- **Z the front, Shift the rear.** `a` works the front's attachment and Shift the rear's (`Game::KEYS`, the engine's A94), each as that attachment took `a` before: the head and the grinder held, the grapple and the processor on a fresh press and the processor's saw held, the trailer's winch held and its unload pressed. The trailer's keys move from Z to Shift with it. Both ends work in one step if both keys are down. The hint bar names each key with its end's hint, keeping as many as fit before "X get out".
- **Swapping near the barn.** Within a cell of the apron's (`barn::apron_box`, 3 by 3 cells), so the tractor need not stand on the apron itself, a fresh `a` puts on the front the next attachment owned in the order head, trailer, grapple, processor, grinder, and then none, skipping the one on the rear and the trailer; a fresh Shift does the same for the rear. With only the head, `a` there takes it off and puts it back. Refused out loud while the trailer is loaded or the grapple holds a log. The hint names what goes on ("Z grapple", "Shift trailer") or what comes off ("Z head off").
- **The tractor's stump grinder.** Sold at the garage once the tractor is owned, $1,500 (*first guess*), kept in the barn, on either end. Backed up or driven to a stump within `GRIND_REACH` (4 px) of its end, a fresh press of its key starts it and holding it grinds `felling.stump_bites` bites over `grind_steps`, 30 steps, half a second: four times the hand grinder's speed. Let go sooner and the bites stay in the stump. A key held from before does not start it. Its sounds are the hand grinder's.
- **The trailer takes 4 logs** (was 3).
- **Drawn on its end.** The tractor is a bare body and each attachment its own three sprites, drawn for the front (`_side`, `_near`, `_far`); on the rear `tractor::parts` flips the side view behind the big rear wheel, and moves the end views over the roof or below the body. The baked sprites of D56 and D60, one per attachment and view, are gone.
- **Kept.** A save keeps each end's attachment (`Kept::ends`); one made before keeps only the front's, the trailer from its load as before.

Turned down: F and E, which the engine does not pass to a game and is read-only from here; the trailer on the front, which would have to be pushed; the grapple loading and unloading the trailer, which the designer did not want; a menu at the barn to pick each end, where two keys cycling do; the felling head fixed to the front and the trailer to the rear only ("fixed ends"), which the designer turned down for any end.

## D65. The river swells and splashes

**Decided** (2026-12-03) by the designer: "can we add something to the water to slightly \"lift\" it up and down on the river? or just a small splash or something? pond is fine. but i think it would make the river feel more like it is moving".

- **Swells.** One open river cell in five (`SWELL_ONE_IN`) sets off a swell every 3 to 7 s, a crest of `water_light` over a trough of `water_deep`, as the glints are drawn but longer: it builds from 4 pixels to 12 and settles over 2 s (`SWELL_LENGTHS`), riding east a pixel every 4 steps, the glints' drift, so 30 pixels in all. It shows only where both ends of its crest and trough are over open water, so never on the bank.
- **The lift.** A wave runs down the river (`lifted`): each pixel column is up a pixel for half of each 1.2 s and down for the other half, a turn later the further east over 48 pixels, so a swell rises and falls as it rides and the swells near each other rise one after another downstream. Only the swells lift; the tiles and the banks stay put.
- **Splashes.** In each river water cell with a crossing east of it (the ford, the bridge's deck and gap, the trestle: `CROSSINGS`) and water or a crossing above and below, so never at a bank, a splash breaks every 0.75 to 2 s: six frames of a few drops thrown west and up off the face and falling back (`SPLASH`), bright and light, inside the cell.
- Like the glints, nothing is kept: all from a hash of the cell and the clock's `time`, flat rects drawn after the tiles under every shadow, so a frame draws the same every time and a save holds nothing new. The pond, the homestead's and the town's, gets neither.

Turned down: a displacement of the river's rows, which would wobble the banks and the bridge as D51 found; moving the water's tiles, which the engine's ground cannot; swells on the pond, which the designer wanted left still; splashes on the downstream side too, where the glints already show.

## D66. The rail station: bought at its sign, a flatcar the northbound train takes home

**Decided** (2026-12-03) by the designer, at "lets add the train station". D7 had the station Decided as a late purchase that ships wood back, and *Proposed* that it moves logs only, on a schedule, from a flatcar loaded before the train comes. Asked four questions, the designer took each of the agent's proposals: bought at a sign on its site for $4,000; every northbound train stops if the car has logs and brings them into stock as it passes the homestead's crossing; any log onto the car, every way in; what the stock has no room for sells as scrap. Built as M15 on branch `m15-station`, in its own worktree, beside the sessions in the main one; numbered D66 when merged after their D61 to D65.

- **Bought at its sign, standing at once.** A sign stands on the station's site (`station_site`, far south on the line's east side, over the river) until it is bought. A fresh `a` there pays `[shop] station_price`, $4,000 (*a first guess*, after the tractor's $3,000), as at the bridge's sign; no store sells it. It is refused out loud without the money, or with anyone or anything on its cells (`barn::Blocker`). Bought, it stands at once: a depot, 5 by 4 cells; between it and the ballast a siding, drawn flat, with the station's flatcar on it, its cells solid; and a loading zone beside the car, 3 by 5 cells, outlined in the drop zone's yellow. `scripts/make_map.py` clears the 3 columns between the site's clearing and the ballast to dirt (`STATION_PAD`), so the siding stands beside the line; that took 2 pines off the map, both south of the river, so every tree north of it keeps its id and the save's version stays 2.
- **The car takes any log, every way in.** The zone works as the warehouse's drop zone does, but onto the car: `a` loads the piece carried, the sled's log, the trailer's logs (a part of it in the zone), the grapple's log and the pieces on the truck's bed, up to `[station] capacity`, 6 logs of any length, whole trunks too. A full car refuses out loud. Goods are not shipped, and the truck keeps them. With the tractor's two ends (D64), the grapple loads with its end's key and the trailer with Shift, as each unloads into stock.
- **Every train north stops for it.** A northbound train comes every 6 minutes (one train every 3, by turns). If the car has logs when it comes, it slows and stops with its last car beside the station's, whistles, waits `wait`, 3 s, and takes them; whatever is on the car then goes, so there is no button to seal it. It pulls away slowly, the logs on its last car, drawn as a bare flatcar with them over it. A train coming to a bare car runs through, and a train south never stops. The station is past the far edge's warning, so the hint bar in the zone says what is on the car and when the next train north comes ("car 4/6  train 2:31", "train coming").
- **Home as it passes the crossing.** The logs go into stock as the train's tail passes the homestead's crossing, as many as there is room for; the rest sells as scrap at the scrap rate, paid at once. A train sleep takes off the line delivers its logs at that morning, before the save.
- **Kept.** A save keeps the logs on the car; the station is among what was bought, and a load stands it on its site with them. A train's load is never in a save, since the morning brings it home.

Turned down: the station in a town store, which takes the place out of buying it; money and timber with the station standing the next morning, as the barn does, which the barn already does; a button to seal the car, which turns the train's coming into a menu; every train stopping, which halves the wait and the choice D7 wanted ("one more tree, or let it go?"); the load turning up the next morning, which loses the train seen carrying it; the rest left on the car or the stock let over its capacity when it is full, which either strands logs far from home or makes the bigger warehouse matter less; a siding joined to the line by a switch, which the rail code's one straight track does not have, so the siding stands apart with a buffer at each end, for the designer to judge.

## D67. The truck's small trailer

**Decided** (2026-12-03) by the designer: "we need to maybe add another small trailer. so the truck can hold 2 stacks of 6 instead of 1 stack for cut wood." Asked, they chose a trailer drawn behind the truck over a bigger bed, and took the agent's proposal for what it carries and where it is sold.

- **A trailer, not a bigger bed.** It is drawn behind the truck and follows its path at home as the tractor's trailer follows the tractor's (D58): `trailer_gap` (24) pixels back along the trail of the truck's middle, its box no wider or longer than the truck's whichever way either faces, so it is on open ground wherever the truck has been and never snags (D41). It blocks a fall, a put-down and a sapling as the truck does, and the train waits for it. The logger walks through it at home, as through the truck.
- **The truck's bed made longer.** It holds `trailer_capacity` (6) more loads, pieces or armfuls of goods, so the truck holds 12; the loads past the bed's six are drawn on it. Everything that loads or unloads the truck (by hand, from stock at the door, the grapple, the drop zone, the Bed tab in town) works on the twelve as one, and `a` at the trailer with a piece or goods loads the truck as `a` at the truck does.
- **Hitched for good.** Bought, it is hitched behind the truck, wherever the truck stands; there is no unhitching. A save keeps its loads with the truck's bed, and a load hitches it again.
- **To town too.** The truck keeps to the town's straight street (D59), so there the trailer stands the gap behind it along the street, solid as the parked truck is: the logger and the townsfolk go round it, and the truck waits for anyone in the trailer's way too. Coming home, it is hitched behind the truck at the west road's end, as far back as the road leaves room.
- **Sold at the garage**, $800 (*a first guess*), once the truck is owned.

Turned down: a bigger bed with no trailer, simpler but no new thing to see; a trailer for pieces only, which would leave goods at six; unhitching and parking it, which nothing yet needs; a trailer that turns on its own drawbar, where following the truck's trail is what keeps it from snagging.

## D68. Two more bigger warehouses

**Decided** (2026-12-03) by the designer: "we also should allow 1-2 more upgrades for warehouse size so you can spend more time stockpiling before going through orders." Asked, they took the agent's proposal of two more.

- **In turn.** The warehouse's shop sells the second bigger warehouse, +12 for $600 (30 pieces in all), once the first (+6, $150, D26) is owned, and the third, +18 for $1,500 (48 in all), once the second is. The prices are *first guesses*.
- **The woodpile goes round.** The stock showed as stacks of six right of the warehouse, and a fourth stack would run onto the barn's lot (D56). The first three stacks stay where they were; the next go on the warehouse's west side, up to six stacks, and each stack holds eight once the stock holds 48. With the lean-to moved onto the west wall (D69), they stand behind it, above its roof on the open ground north of it, when the two were merged.

Turned down: one bigger step to 36, and smaller ones to 24 and 36; taller stacks from the start, which would change the look of a small stock.

## D69. The workshop beside the warehouse, its own menu, and the offcut rack

**Decided** (2026-12-03) by the designer: "lets move the shop to the left of the warehouse (still connected) as opposed to left in front ish. also, it should be its own menu that shows make. maybe it also adds an option for a small storage that only takes smaller pieces of wood to help you stack those up more efficiently". D53's lean-to was drawn over the warehouse's front corner, and its Make tab crowded the warehouse's menu to six tabs.

- **Beside the wall.** The lean-to stands on 4 by 2 cells west of the warehouse's footprint, on its bottom rows, its sprite meeting the warehouse's first column: a corrugated roof stepping down westward from the wall, an open front on a dark back wall, the workbench. Bought, its cells are building, raised as the barn's lot is (`barn::raise_on`), and the purchase is refused with something on them (`barn::lot_blocker`): the logger, the cow, a vehicle, wood, or something solid. The yard there was open dirt.
- **Its own menu.** Asked how it opens, the designer chose a zone outlined in front of the bench, 2 by 2 cells, as the drop zone is at the door, over facing the bench. `a` there with empty hands opens the workshop's menu, `Store::Workshop`, its tabs Make and Shop; the warehouse's menu goes back to its five.
- **The offcut rack.** Asked, the designer took each proposal: 12 pieces of 1.5 m or less, $150 in the workshop's shop, and filled on its own. Short pieces are those no order asks for (orders start at 2 m) and the workshop uses most. The stock stays one list; the rack is a rule on room (`warehouse::Room`): a short piece takes the rack's room first and the woodpile's after, a long one the woodpile's only, which keeps its capacity. Every way into stock goes by it: the drop zone, the sled, the grapple, the trailer and the truck, a load unloading each piece that fits, in order. The rack is drawn under the lean-to's roof with an end for each piece in it, and the woodpile without them. The hint bar says "Z rack 3/12" for a short piece going in, and the Stock tab's foot how full the pile, the rack and the shelf are.

Turned down: a rack apart from the stock, filled by hand at the workshop, which the designer passed over for filling on its own; 2 m pieces in the rack, since orders ask for them; the zone at the bench taking deliveries too.

## D70. Decorating the homestead

**Decided** (2026-12-03) by the designer, at "i want to be able to play the benches, birdhouses, ect on my own map. some other decorations would be fun too". Asked, they chose each of the agent's leans: `b` sets one down; small touches rather than looks alone; all four new decorations offered; and those made in the workshop. This changes D59, under which an armful was never set down.

- **Set down with `b`.** Carrying an armful at home, `b` sets one good down on the cells ahead of the logger, where a ghost shows them, cream where it may stand and barn red where it may not, as planting's ghost (D31). A bench, a table and a planter take two cells across, a picnic table three by two, the rest one; a good wider than one cell runs right of the cell ahead facing up or down, and back from it facing a side. In town `b` is still refused: the town's marks are the asks' (D57).
- **Where.** Grass, dirt and gravel take one. Water, the rails, buildings and trees do not, and what has to stay clear does not: the drop zone, the barn's lot and apron, the workshop's lean-to and the zone at its bench (D69), the rail station's depot, car and loading zone (D66), and round where the logger wakes and comes home from town and where the cow, the truck and the tractor arrive or wait, so nothing bought or loaded is ever boxed in. Wood lying there, a stump, the cow and its trail, a vehicle or its trailer (the truck's too, D67), an animal or another decoration refuse it.
- **Solid, and the ground it stands on.** A decoration's cells are of a solid kind that looks like its ground: `prop` on grass (D57's), and `decor_dirt` and `decor_gravel`, new, ranked beside dirt and gravel so no seam shows. So the logger, the vehicles, a fall, a piece put down and the animals keep off it as off a building, with nothing new to check. Picked up, the cells are their ground again.
- **Picked up again.** `a` held at one lifts it into the arms, as a piece is lifted (a tap at a piece opens cut mode, D22; at a seat it sits). With an armful of the same good and room in it, a fresh `a` adds it.
- **Sitting.** A tap of `a` at a stool, a chair, a bench or a picnic table sits the logger on its seat nearest them, drawn sitting, facing down: on a bench or a picnic table there are two or three places. Any button gets them up where they stood; their body never moves, so getting up can never put them in anything. Sitting, they startle no animal, so a deer may graze up close. There is nothing else to it: no time passes faster, no stamina.
- **A bird at the birdhouse.** By day, a bird sits on a birdhouse one two-minute visit in two, by a hash of the day, the visit and the birdhouse, as on the town's walls (D57). When the logger, on foot and standing, comes within a bird's `shy`, it takes off as a bird of the wildlife (D36), heard as a startled bird, and that birdhouse has none till the next visit.
- **A lamp post** is lit from dusk to dawn as the square's lamps are (D54).
- **New goods, made in the workshop.** A lamp post (pine 2 m and 0.5 m), $65; a planter of flowers (two of 1 m), $50; a picnic table (three of 2 m), $150; a signpost (1.5 m and 0.5 m), $50; a mailbox (1 m and 0.5 m), $45: listed on the Make tab after the goods for town, sold at the general store as the rest, signposts and mailboxes two to an armful and the rest one. The pays follow D62, about two and a half times their wood, each as the good of the same wood pays (the mailbox as the stool); first set near the goods' before D62 and raised to it when merged. The town's sprites serve the stool, the chair, the bench and the lamp post; a birdhouse stands on a post, fence posts are joined by rails to the posts east of them, and the table, the planter, the picnic table, the signpost and the mailbox are new (`decor.sprites`), as is the logger's sitting frame.
- **The Make tab scrolls.** With eleven goods it has more rows than fit over its description, so every tab shows at most six rows over a description, ten without, scrolled to keep the row picked in view, a `^` and a `v` at the end of the first and last rows shown where there are more.
- **Kept.** A save keeps every decoration, its cells and the ground under them.

Turned down: a Decorate tab moving a ghost about without carrying, which leaves out the walk that makes placing feel like the logger's own work; the woods kept wild with decorations only near the warehouse, which the designer did not pick; decorations walked over like stumps, which would let a fence fence nothing; turning a good to face another way, which the town's sprites have no frames for; the new decorations bought ready-made in town, which skips the workshop that makes the rest; and a sit that passes the time or rests, which would add a need the game has none of.

## D71. Windy days

**Decided** (2026-12-04) by the designer, at "could we do slightly windy days? like the trees barely sway, slight \"wind\" effects in the air, ect?". The agent chose the rest, for the designer to judge in play and tune in `[wind]`.

- **Which days.** A day is breezy by a hash of its count, one in `one_in` (2), and the first day always, so a new game shows it at once. A calm day has nothing of the wind. There is one strength: slight.
- **West.** The wind blows west, the way the train's smoke has drifted since D28, so the two agree.
- **Gusts, not a steady sway.** A gust is a front running west at `gust_speed` (48 px/s), one every `gust_every` (7 s) at any place, one in `gust_skip_one_in` (3) not coming; each tree's comes up to `ragged` (28 px) early or late by its cell, so the woods ripple. A tree leans while its gust passes, `lean` (0.6 s), and stands again. A steady sway of every tree at once read as the whole picture wobbling; a gust you can watch cross the woods reads as wind.
- **A pixel at the crown's top.** Each look of the pine and the maple has two lean frames, the top rows of its crown a pixel left and a pixel right, down to `MOST` rows (10 for a pine, 6 for a maple) or the first row that would leave the frame, written by `scripts/make_sway.py` from the hand-drawn frames (`trees::FRAMES`, 24 a species). A tree flipped by its look takes the right lean, so every tree leans west on screen. The trunk and the shadow stay where they are, and a tree shaking from a blow does not lean. The engine's turn was turned down: a stretched sprite is not turned, and a nearest-neighbour turn of a whole tree jags every edge and moves the trunk.
- **Leaves.** One tree in `leaf_one_in` (9) loses a leaf to a gust, a maple's two pixels of green that flicker as it turns, a pine's needle cluster one, blown west at `leaf_speed` (30 px/s) as it falls 14 px over 100 steps.
- **Streaks of air.** Each block of the air, 48 by 32 px, holds one streak a turn in `streak_one_in` (5): a pixel-high wisp a step up the ramp of what is under it (`Blend::Lighter`), with a shorter tail under its east half and, when long, a cream core so it reads over the busy grass, growing to 10 px and shortening away over 1.2 s as it runs west at `streak_speed` (80 px/s). A wisp only a step lighter was lost in the grass.
- **Drawn, never kept.** Gusts, leaves and streaks are hashes of where they are and of the clock's steps since the first morning (`water::time`), as the water's glints are (D51): the same frame every time, in town too, its pines leaning as the homestead's, and nothing in a save. The leaves and the streaks are drawn over every figure after the smoke and under the night's light, which dims them.

Turned down: a sound of wind, which the designer did not ask for and the sounds have no ambient loop for; wind slowing the logger or moving the smoke faster, which would make it more than a look; saplings and grass tufts swaying, which have no frames for it (the tufts are the map's scatter).


## D73. The cow's seed planter, and saplings put back

**Decided** (2026-12-04) by the designer, at "can we add an attachement for the cow that allows you to swap the log pull for a seed planter? also, we need a way to put seeds back in the barn if you don't want ot plant them after buying them. for the cow planter, maybe you hold shift and it starts going straight and auto spaces and plants a you walk. no steering till you let go or something." The agent offered defaults and the designer said "Yes, use defaults".

- **Bought at the farm.** The planter is $400 at the farm in town, on sale once the cow is owned, as the cow's own thing comes from the one who sold the cow. Bought, it waits in the yard.
- **Swapped in the yard, not at the barn.** The cow comes long before the barn, so whichever of the sled and the planter is not hitched stands at a spot three cells below the cow's spawn (`planter::SPARE`). Leading the cow there, `a` at it swaps them; with a log on the sled it is refused, as the tractor's swap is while it holds a log (D64).
- **Shift held plants a row.** Leading the cow with the planter and saplings in hand, holding Shift locks the logger to the way they face: they walk straight on, the arrows doing nothing until Shift is let go, at the walk's pace. The planter, at the sled's place on the trail, plants from the saplings in hand. Planting begins only once it reaches where Shift was pressed, so the curve the cow is still walking off puts no sapling off the line.
- **Every second tree cell.** The planter drops a sapling in the map cell under its middle once it has left it, in every `spacing` (2) tree cells along the row, counted from the last it planted. A cell that takes none (not grass, taken, wood on it, a vehicle) is passed over quietly, with no refusal's sound, and the next tree cell is tried. It stops when Shift is let go, when the saplings in hand run out, or when the logger is held up by something solid. The rows stay a little uneven, each sapling moved by the hash of its cell as the map's pines are (D31).
- **No snap to the grid.** The agent proposed sliding the logger to the middle of their row as Shift is pressed; a straight walk keeps the planter's middle in one row of cells anyway, so the snap was left out.
- **Saplings put back.** The warehouse's Stock tab has a row for the saplings in hand, whose `a` puts them all back into the warehouse, and one for those kept there, whose `a` takes them all out into the hands. Saplings kept do not offer `a` on grass; the planter plants only from the hands. The designer said the barn; it is the warehouse, since the saplings are bought there and the barn may not stand yet. There is no selling back.
- **A crate of 25.** The warehouse's shop sells a crate of 25 saplings for $110 beside the bundle of 5 for $25, since a planter wants many at once.
- **Kept.** A save keeps which of the two is hitched and the saplings kept in the warehouse; the row under way is not kept.

Turned down: the swap at the barn's apron, which the cow would wait for until the barn is built; refunds for saplings, which would make buying and selling them a loop with nothing in it; steering while planting, which the designer turned down for a straight row.


## D74. The train's logs come home to a log deck

**Decided** (2026-12-04) by the designer, at "lets have all the train logs drop off in a pile or something by the train station stop near the barn. instead of straight into the warehouse. so you haul them over with tractor or cow ect." Asked where, the designer chose logs lying on the ground over a rail-side shed with its own stock, and "lets make it like 32 logs. if there is more then that, it wont pick them from down below." The agent chose the rest.

- **Where.** West of the track and just north of the homestead's crossing, 16 by 14 cells from the crossing's northern signal (`log_deck::AREA`): beside the ballast, its bottom row along the road from the yard, the nearest open side of the line to the warehouse and the barn.
- **Laid when the station is bought**, since it is the station's other end; before that the woods stand there as they always have. The map is left as it is: laying the deck takes the pines on it out of the world, as felled, keeping every other tree's id, so saves need no new version; their stumps go too, a sapling planted there comes back into the hands, and its grass and trunk cells turn to dirt. A load lays it again.
- **Logs on the ground, not a store.** They lie as any log does, so every way of moving a log already works on them: lifted, sledded, winched, gripped, loaded on the truck, bucked where they lie. They lie north and south, a cell wide, in lanes from the rails west and from the road up, packed with no gap, since the logger and the vehicles cross lying logs.
- **The train stops for it.** A northbound train with logs stops past the crossing, its last car beside the deck, the track open behind it, waits the station's `wait` (3 s) and lays them.
- **32 at most, counted on the ground.** Every log with a cell on the deck counts, the logger's own put down there too. The train takes from the car only the logs, the first loaded first, that fit the deck as it is when the train reaches the station, and passes it by while none fit; the rest wait on the car. A log that no longer fits when it comes, the deck filled meanwhile, sells as scrap, as the stock's overflow did.

Turned down: a shed at the deck with its own stock and menu, which the designer passed over for the pile; the logs going on into stock once the deck is full, which would leave the deck pointless; a deck before the station is bought.


## D75. Long logs out of stock

**Decided** (2026-12-04) by the designer, at "we need a way with the logs in the warehouse to remove them. over 4m cant get removed from the warehouse." Of the agent's choices, the designer took "onto what's at the door, else the ground".

- **The order at the door.** The truck at the door, as since D59, takes anything; then, for a log too heavy to lift alone, the tractor's grapple with its jaws empty reaching within a cell of the drop zone, the trailer with room and a part within a cell of it, and the sled of the cow led. A piece light enough still comes into the arms.
- **Else the ground.** The log is set out lying south from the row below the drop zone, its first cell a row clear of the zone so a press there still opens the menu and not a lift, in the clear column nearest the zone's middle, six either side at most, where a put-down would be allowed. The menu stays open for the next, as it does loading the truck. With no column clear it is refused, "no room outside".
- **No ghost.** The menu covers where the log will lie, so the hint bar says what `a` does instead: "Z to grapple", "Z load trailer", "Z load sled", "Z set outside".

Turned down: refusing a long log without a vehicle at the door, which the designer did not pick.


## D76. The trailer rolls every log off at once

**Decided** (2026-12-04) by the designer, at "can we also the trailer roll off all 4 in line isntead of unloading 1, then moving tractor, unloading a second ect". The agent chose the rest.

- **All at once, side by side.** `b` on foot at the trailer rolls every log off in one press, the last loaded first. The first lies where one log did (D58): from the cell under the logger's feet, or the one behind them if that touches the trailer, toward the trailer's back. Each next one lies a row further from the trailer, parallel to it, so four logs make one tidy row of logs beside where the trailer stood.
- **A blocked row passed over.** A row where a put-down would be refused (another log, a tree, the rails) is skipped, looking `ROLL_SKIP` (3) rows past the logs' count; logs that find no row stay on. With no row clear, it is refused as before.
- **Ghosts for all.** A ghost shows where each will lie before the press.

Turned down: rolling them end to end along the trailer's way, which would need a long clear run and leave them far from the logger; a hold to roll one at a time, which the designer asked to be rid of.


## D77. The river runs west, and the mill sends logs down it

**Decided** (2026-12-04) by the designer, at "can we also add near the far east of the river a \"lazy river\" dropoff? make the river flow from east to west and you can add logs at a \"mill\" or something and they go down to another pickup point like the train station but at the river below the barn." The agent chose the rest, for the designer to judge in play.

- **The river runs west.** Its glints drift west, its swells ride west, the wave that lifts them runs west, and its splashes break on the east faces of the ford, the bridge and the trestle. Nothing of it is kept, so saves are untouched.
- **The mill, at the far east.** On the north bank below the hill road's southern landing, which the truck and the tractor reach by road, so no crossing is needed. Paid for at a sign in its yard, as the station and the bridge are, $3,000: less than the station, since it is slower and holds no load of its own. Its site is found from that landing, as the log deck's is from the crossing's signal, so the map is not edited. Buying it clears its yard to dirt and stands the mill, a loading zone and a chute.
- **Every way in, as at the station.** The piece carried, the sled's log, the trailer's logs, the grapple's log and the truck's pieces, any length, the same keys and presses as the station's car. No car to fill: each slides into the river in turn.
- **Floating, seen.** Each log floats west along the river's middle, found from the map's cells and smoothed, at `drift` (12 px/s, about 160 s from the mill to the boom), hidden under the trestle's and the bridge's decks, rising and falling with the wave. Logs never overlap: one waits in the chute until the last afloat is clear of its mouth, and each keeps `GAP` behind the one ahead.
- **The boom below the barn.** A landing on the north bank south of the barn, 24 by 12 cells from the warehouse's spawn, with a skid road 4 cells wide from the yard through the woods, cleared when the mill is bought as the log deck is (D74): trees taken out as felled, ids kept, no save version. Logs lie east and west there, along the water, from the boom's end.
- **32, and waiting rather than scrap.** The landing holds `landing` (32) logs, every log on it counted, and the mill takes no more than the river and the landing have room for. Unlike the train's deck, a log with no room is never sold: it waits at the boom, the rest queued behind it, and lands as soon as there is room. Sleep lands them all that fit; a save keeps the rest waiting at the boom.

Turned down: an edit to the map for the mill's site and the landing, which would renumber the trees and need a new save version; a landing on the ballast by the trestle, which only the walk along the track reaches; selling a log with no room as scrap, which the slow river makes needless.

## D78. The mill's sign in the open, its mark on the map, and a south bank zone

**Decided** (2026-12-04) by the designer, at "yes add teh label. also, if you cant already, make sure you can add logs from north and south bank once it is built. i am here and still cant find it", after they could not find the sign. The agent chose where.

- **The sign in the open.** It stood 13 cells east and 12 south of the southern landing, deep in pines whose crowns covered it and the logger reading it. It now stands 3 cells east and 3 south of the landing, on its dirt at the head of the yard where the hill road ends, and a test checks no crown hides it or the logger at it.
- **Marked on the map.** The map screen marks the mill with "Mill" below it, at the sign until it is bought and at the mill after.
- **A zone on each bank.** Buying the mill also clears a clearing on the south bank (16 by 8 cells, its trees taken out with their ids kept, as the yard's are) with a loading zone of 5 by 5 and a chute up from its head into the water, in the north chute's columns, so both share one mouth and the float's order is unchanged. Either zone takes logs every way the north one does. Nothing is kept for it, so saves are untouched.

Turned down: a second mouth east or west of the first, which would launch logs into the line afloat; moving trees on the map, which renumbers them.

The south bank's zone was taken out again (D83).

## D79. The cabin: a ruin on the far bank, fixed up with logs, a place to sleep

**Decided** (2026-12-04) by the designer, at "lets make it a fixed location. its not something you buy. just maybe bring some different sizes logs or something to fix it up. it is just a save location for now. we have added train and river to move logs closer to home so no need for that there now." This settles D11's cabin; its headlights are D80's. The agent chose the rest, for the designer to judge in play.

- **One cabin, where the map put it.** It stands on `cabin_site` on the far bank, at the end of the logging road's spur, from the start: a ruin, its walls half down and no roof. No sign, no price, no other site: the player does not choose where.
- **Fixed up with logs of three lengths.** Outlined in front of it, a zone takes logs as the station's does, by every way in (carried, the sled's, the truck's bed, the trailer's and the grapple's), but only those it still needs: by default 2 of 4 m, 3 of 2.5 m and 3 of 1.5 m, of any wood (`[cabin] needs`). A log of another length, or one more than it needs, is refused and stays where it was. Any wood, since the maple round it is too heavy to carry past 2.5 m and the pine is across the river: the 4 m logs want the cow, the truck or the tractor, the shorter ones a walk. The logs brought lie in a pile beside it.
- **Whole at once.** The last log it needs makes it whole there and then, the pile used up, with no wait for morning: the walk out there is the wait.
- **Just a bed.** Whole, a fresh `a` at its door from dusk to dawn sleeps, as the warehouse's Sleep row does, with the same morning and its save; by day it is refused. A save remembers which bed was slept in, and a launch wakes the logger at the cabin's door or at home. Sleeping at the warehouse again makes home the bed.
- **No stash.** D11's store for logs not yet hauled is dropped: the station's train (D66, D74) and the mill's river (D77) bring far logs home.
- **Kept.** The logs brought so far, whether it is whole and the bed, in a save; a save without them is a ruin and a home bed, so older saves load.

Turned down: buying the cabin, which the designer turned down; logs of one species, which would make a 4 m maple log the only way, by sled; a menu of what it needs, when the hint bar at the zone says it.

## D80. Headlights, and a cap where lights overlap

**Decided** (2026-12-04) by the designer, at "lets add headlights to vehicles instead of circle glow. i think circle glow for player is fine (turn off if in a vehicle). also for lights, we need to fix when a player has its glow while standing say under a lamp. its to bright. can we do max brightness or is that going to hard to achieve?" The agent chose the rest, for the designer to judge in play.

- **Headlights, built in.** The truck and the tractor each have them, not a purchase (D11 had them one; the designer's words make them part of the vehicle). From halfway through dusk to halfway through dawn, as the other lamps, the vehicle the logger drives shines a beam from the middle of its footprint's front end, the way it faces: the engine's own cone light (`.cone(direction, half_angle)`), `headlight_radius` 72 px (9 cells) and `headlight_spread` 0.4 rad either side, in `headlight_color`, the train lamp's. On the homestead and, for the truck, in town. A vehicle standing with no one in it is dark.
- **No lantern at the wheel.** While `truck::riding` (the truck at home or in town, or the tractor), the lantern is not drawn; getting out lights it again.
- **The cap.** The engine adds lights into a sum per pixel (its rule 16) and has no blend that keeps the brighter, so a lantern under a lamp post doubled it. The engine is read-only here, but every part of its rule is public (`FALLOFF`, `BAYER`, `LIGHT_ONE`, `turn_of`), so `src/lights.rs` works out, pixel by pixel and exactly as the engine will, how much light each pixel already has, and puts each light down to fit: whole where it fits under `light_max` over the ambient (one full light: the brightest, `#fff0b4`), and otherwise cut into `light_sectors` (16) cones round its middle, each sector at the reach, in eighths of the radius, and then the strength, that gives the most light without any pixel it lights passing the cap. A sector with no room is left out. So the cap is exact, not approximate: no pixel, anywhere, ever gets more light over the ambient than `light_max`, each channel, and a test reads the engine's own sums round a lamp post with the logger under it.
- **Who gives way.** The lights go down in order: the lamps (the homestead's lamp posts, the square's), the windows, the train's lamp, the signals, then the headlights, and the lantern last. The later gives way to the earlier, so under a lamp post the lamp lights the logger and their lantern adds nothing there; a step away, the lantern lights the side away from the lamp in full and reaches toward it only as far as there is room. Two lamp posts set side by side no longer double their middle either.
- **Smaller things.** The menus, the map, the book and the talk box sit in a frame of planed wood (`hud::panel`), and the book's pictures stand among pines and flowers or reeds and pads; the engine has a brass-banded boiler, coal that glints and side rods that turn; a fish leaps now and then; a raindrop splashes where it lands; and the church's bell swings as it rings.
- **What it costs.** A light alone is drawn as before, one light. Only a light that meets another is cut, up to 16 cones of the engine's, and the work is in the draw, a few thousand pixels a light, nothing kept. The sectors of a light hold each of its pixels once, which a test checks for every pixel and each beam, so a cut light shows no seam of its own: where nothing limits them its sectors light exactly what it would whole. Where they are limited, a sector's edge can show as a straight step in the falloff, a shadow cast from the lamp.

Turned down: dimming the lantern by how lit its middle is, which still let the stack through between them (half again too bright a step from a lamp); dimming the whole lantern by the brightest pixel under its disc, which turns it off whenever a lamp is within 6 cells; a second light layer, which multiplies with the first and caps nothing; and a change to the engine. What the engine would need for a true max cheaply is a light layer that clamps its sum, `lights(ambient).max(color)`, each channel at most `color` before the multiply, or a light that keeps the greater of its amount and the sum's instead of adding: with either, `lights.rs` would be one line.

## D81. Menus wrap round and keep inside their panels; the map lists the asks taken

**Decided** (2026-12-04) by the designer, at "can we fix the menus where the words go outside the UI? also, if you accept a quest, can it go below the town on the map?" and "can you make it "loop"? so if i am at the top and click w, it insta puts me at the bottom of the menu and if click s it puts me at the top." The agent chose the rest, for the designer to judge in play.

- **Rows wrap.** In every menu (the warehouse's, the workshop's, a shopfront's, the notice board's, the truck's), up on the first row picks the last, and down on the last picks the first; the window of rows shown scrolls to it.
- **Nine rows with no description.** A tab with no description at its foot shows 9 rows, not 10: the tenth ran past the panel's foot (the truck's Drive tab, nine stops and Home). The tenth scrolls into view as the others do (D70).
- **The hint bar fits.** A line longer than the screen closes its gaps to a single space, which keeps every hint for the truck's Drive tab and the tractor with the trailer on; if it is still too long, it drops the menu's `<> tab` first, then its `^v pick`, which the menu shows of itself, and only then the hints before the last; the way out (`X close`, `X get out`) stays.
- **The map's key in rows.** With the cow, the truck and the tractor owned and the bridge out, the key under the map ran off the screen's right edge; it now takes a second row above the first when it needs one.
- **The asks under the town.** Under the town's box on the map screen, in the room west of the map: "Asks", then each ask taken, who asked with how much is handed over ("1/3") or "ready" in yellow when what they want is in the arms, and under it what they want, as the board says it ("3 Fence posts"). Nothing with none taken.

Turned down: shortening the menus' words, which the other tabs need; a wider panel, which the canvas has no room for; marking the askers' homes in the town's box, too small at two cells a pixel to tell one home from the next.

## D82. Wheels that turn, and logs afloat under the decks

**Decided** (2026-12-04) by the designer, at "lets add vehicle tires rotating. also, can the logs stay below the bridge? they half go over it for a bit". The agent chose the rest, for the designer to judge in play.

- **Which wheels.** The truck's, its small trailer's (D67), the tractor's (D56) and the log trailer's two bunks' (D58), at home and the truck's in town. The train has no tires and is left as it is.
- **Only the pixels that move.** Each view of each vehicle has a sprite of its moving pixels alone, drawn right over the body with the body's origin and flip, so the body's art is unchanged but for the truck's and its trailer's fixed hub pixel, taken off. From the side a hub's dot goes round each small wheel and a spoke turns through the tractor's big rear wheel's hub; from the front, behind or above, the treads' lugs run along the tires, slanted and mirrored side to side. A test checks every pixel of every frame lies on the body's tire.
- **From where it stands, nothing kept.** The frame is picked from how far the vehicle stands along the way it rolls (`wheels::along`): its x from the side, mirrored when flipped, and its y from the front or behind. So a wheel turns only as it moves, as fast as it moves, the right way, and a save keeps nothing new. Coming on, the lugs run down the tire; going away, up it.
- **No wagon wheel.** The truck rolls 2 pixels a step, so its wheels change a frame every 2 pixels, one frame a step, never two of three, which would read as turning back; the tractor's big wheel a frame every 3, an eighth of a round.
- **Logs afloat under the decks.** A log afloat was hidden only while its middle was under the bridge or the trestle, so a long one lay half over the deck coming and going. Now each column of it is drawn only off the deck (`mill::decked`), so it slides under a column at a time; a crown's tip, cut by the deck, shows as the bark's middle lines.

Turned down: wheel frames in every body sprite, which multiplies the art by the frames and the tractor's two wheels' counts; a distance rolled kept in the state, which a save would need and the place gives for free; redrawing the deck's tiles over the logs, which the engine draws for a whole map at once.

## D83. No mill zone on the south bank, and the mill at $1,500

**Decided** (2026-12-04) by the designer, at "i think we need to remove the water mill drop off form the south side. breaks balance to much. allows maple in large stacks to get to the home farm". It undoes D78's zone on each bank.

- **Why.** The south bank's zone stood on the maple side, so a stack of maple, worth four times pine a meter (D47), went straight into the river and floated to the boom below the barn with no crossing at all: the ford the truck cannot take, the bridge's $2,000 and the station's car were all skipped.
- **What is left.** The mill's one zone and chute, on the north bank beside it. Maple reaches it only once brought over the river, as every other way home asks. Buying the mill clears the north yard alone, so the south bank keeps its trees.
- **Saves.** Nothing was kept for the south zone. A save made with the mill bought loads with the south bank's cells grass where its yard was cleared and the trees that stood there gone, as a save keeps the woods; nothing there is solid or takes logs.

- **The price.** At the designer's "can you also lower the cost of the mill to like 1.5k?", the mill costs $1,500, down from $3,000: with one zone it moves pine and maple already brought north of the river, so it is worth less than the station's $4,000 and in reach sooner.

Turned down: keeping the zone but charging for it, or taking pine alone there, which still leaves a way round every crossing.

## D84. A gamepad, through the engine

**Decided** (2026-12-04) by the designer, at "game engine just added controller support. can we add controller support to this game?".

- **What.** The engine's A146 reads every connected pad on the desktop and folds it into the buttons the game already has: the d-pad or the left stick past half its throw is the d-pad, the bottom face button `a`, the right one `b`, Start `start`, and Back opens the shipped player's menu as Esc does. `Input` is unchanged, so the game's code, scripts, replays and saves are as they were. The game pins the engine's commit with A146, and its workflow installs `libudev-dev` for the Linux build, which gilrs needs.
- **Left open.** Shift (`Game::KEYS`, A94) has no pad button: the engine maps no shoulder button or trigger. So on a pad the tractor's rear attachment (D64), the trailer's winch, and the planter's straight row (D73) are out of reach. The game cannot read another pad button itself, the engine being read-only here; the way round is the engine mapping a shoulder button to Shift, or the game moving the rear end's key onto a button a pad has. The hint bar still names the keyboard's keys, Z and X.
- **Checked.** The engine's tests of its mapping; the game's own tests run as before, since its input did not change. Not with a pad in hand, which is the designer's.

Turned down: a mapping of the game's own, which would need the engine's pad code inside the game.

## D85. A second and a third flatcar at the station

**Decided** (2026-12-04) by the designer, at "can we add option to buy a 2nd and 3rd cart at the station? one is good to start with but need more (3k and 5k maybe)". The agent chose the rest, for the designer to judge in play.

- **Where they are bought.** At the station's own sign, which stays once the station stands: `a` there buys the next flatcar, as the station itself was bought (`Item::StationCar2` at `station_car_2_price`, $3,000, then `Item::StationCar3` at `station_car_3_price`, $5,000), and the sign goes once the third is bought. The hint bar says "buy car 2 $3000", or "car 2: short $…". Refused, as the station is, with anything on the car's cells but the woods.
- **Where they stand.** Coupled north of the first car on its siding, lengthened a car's 28 pixels for each (`siding_2`, `siding_3`), so they sit a train's car apart and a northbound train, stopping as before with its last car beside the first, has its last three beside the three. North, since the train's cars run north of its last. Their siding and the zone beside them are cleared of trees, stumps and saplings as the log deck's woods are, the trees' ids kept; the cars' cells are solid.
- **One zone, one list.** The zone stretches north beside every car; the cars' logs are one list, the first car's 6 first, so loading fills them in turn and the hint bar's "car 7/18" counts them together. The train takes as many as the log deck has room for, as before, the first loaded first.
- **On the train.** Each 6 of its cargo ride on one of its last cars, bare under them, the last car the first 6.
- **Saves.** Nothing new is kept: the cars bought are among the purchases, and a load stands them again with their logs.

Turned down: a second siding beside the first, which crowds the zone and the depot; a bigger single car, which the designer's "2nd and 3rd cart" does not ask for; selling them in a town store, away from where they stand.

## D86. Charcoal: the old kiln at the cabin and a big kiln at home

**Decided** (2026-12-04) by the designer, at "lets add a small "kiln" you can also rebuild at the cabin. you can put in like 2m logs or something into the "furnace" and a 8 0.5M logs into the kiln. then after a day they are charcoal (lets say 2 bags). then that unlocks buying a new building near your home. a large kiln. it takes up to like 30 1m pieces of wood and 4m logs or so and after a day it makes more charcoal bags. you can load them into your truck and sell them at the store maybe", and "Yes, build it" to the agent's defaults: the bag's price and counts, the big kiln's price and when it goes on sale, the charge counted in meters of short wood, and the bags waiting at the kiln. The rest the agent chose, for the designer to judge in play.

- **Why.** Wood had one bulk outlet below an order's pay: scrap, at $2 a meter of pine. The log deck and the boom bring 32 logs each, and offcuts pile up. Charcoal pays about $7 to $8 a meter for wood of any length an order never asks for, under an order's $10 and well over scrap, and gives the truck a load to town besides the asks.
- **The old kiln.** A stone kiln stands in ruins west of the cabin on the far bank, from the start and never bought (as the cabin, D79). It works once the cabin is whole. Its first load relights it: drawn whole from the morning it first fires.
- **A load.** A kiln takes a fuel log of at least `[kiln] old_fuel` (2 m) in its firebox and a charge of `old_charge` (4 m) in pieces of `short` (1 m) or less, counted in meters, any wood: eight of 0.5 m, four of 1 m, or any mix. A piece between the two, a second fuel log, or a piece the charge has no room for is refused. Full, it lights at once and burns until the next morning, slept or not, as the barn stands (D56); then the charge is `old_bags` (2) bags of charcoal and the kiln is empty again. While it burns it takes nothing, and smoke rises from its chimney, with an ember's glow at night.
- **Every way in.** By hand, from the cow's sled, the truck's bed, the log trailer and the grapple, as the cabin takes logs (D79): only the pieces it would take, the rest left on.
- **The bags wait at the kiln.** They pile beside it, not on the warehouse's shelf, which one firing of the big kiln would fill. `a` in its zone with empty hands takes an armful of 2 into the arms. From there they go as goods go (D59): onto the truck, back onto the shelf in the drop zone, or sold at the general store for `[workshop] charcoal` ($20 a bag, half again on market day, D57). They are not set down on the homestead: `b` refuses them (D70), and the workshop does not make them.
- **The big kiln.** On sale in the warehouse's shop for $1,500 once the old kiln has fired once, it stands at once on a lot of 4 by 3 cells on the grass south of the yard, west of the skid road (D77), refused like the workshop while something is on it (D69). It takes a fuel log of `big_fuel` (4 m) and a charge of `big_charge` (30 m) of short wood, and makes `big_bags` (12) bags. Being at home, `a` in its zone with empty hands loads it from stock: the shortest log long enough for its fuel, then the longest short pieces that fit, stock's offcut rack (D69) included; the bags waiting are taken first.
- **Saves.** Each kiln's fuel, charge, bags, whether it burns and whether the old one has fired are kept; the big kiln stands again on a load once owned.

Turned down: the old kiln mended with its own list of logs, which would repeat the cabin; exact pieces of 0.5 m and 1 m, which make each charge a long run of cuts with no choice in it; the bags straight onto the shelf; firing a kiln half full, which leaves the choice of when to light it with nothing to weigh.

## D87. Giant oaks in the hills, the jinker that hauls them and the saw shed that cuts them

**Decided in shape** (2026-12-11) by the designer, from "What are your thoughts on modifying the top right section of the map to add MASSIVE trees. They would take special tractor equipment and trailers to handle. A new workshop at home to cut them down to smaller logs." Asked eight questions, they answered "I agree with all, make the equipment more expensive though. And we should allow buying seeds for regrowing them (only a few a week) from a store after you turn in enough wood for a quest or something. And they are expensive and take much longer to grow. We should do something similar for the maple trees". The whole draft is the Claude Doc "Giant oaks in the hills (D87 draft)". Built in six milestones, M17a to M17f (plan.md); the prices and the regrowth's numbers stay *Proposed*, first guesses for the designer to judge, and the regrowth's five open questions take the draft's recommended answers until M17f.

What M17a builds, **Decided**:

- **The giants.** 24 giant oaks stand in the hills' open stands from the first morning, at sites listed in `src/giants.rs`, in the north half (cols 200 to 299, rows 0 to 71): each 2 by 2 tree cells, 4 by 4 map cells with its corner on an even tree cell, its trunk on the middle 2 by 2 map cells of kind `trunk`. Each has a clear fall of 14 cells by 2 at least two ways with every other giant standing, and none stands within 10 cells of another. `Species::Oak`, 22 to 28 m (44 to 56 half meters) by a hash of its cell, used by the giants alone: the hills' 1,210 `O` trees stay pines, and oak is not among the species the map spawns.
- **Placed by code, every id kept.** The old trees under a site are taken out as if felled, as the log deck's and the mill's yard take theirs (D74, D77), so the map file is unchanged and no tree is renumbered. The giants take their ids after the map's trees on a new game. A save keeps each site's giant by id, or none once felled (`Kept::giants`); a save made before D87 stands all 24 on load with fresh ids past its own.
- **The chainsaw alone fells one.** `[giant] chops`, 48 strokes of the chainsaw's 10 steps, 8 s held. With the axe as the best tool (the bow saw does not fell, D34), a fresh `a` is refused out loud and the hint bar says "needs the chainsaw"; the tractor's felling head refuses it too, "too big to grip". The ghost is 2 cells wide and 11 to 14 long from the trunk's side the logger faces, blocked as every fall is (D17), and the logger may stand at any of the trunk's four sides.
- **Lying.** The log lies 2 cells wide (`Trunk::girth`, 1 for every other tree), butt at the stump, walked over like any trunk (D8). The stump is decoration on the giant's four trunk cells, and planting on any of its tree cells clears it.
- **Nothing yet moves or cuts it.** Lifting and the cow's sled, the trailer's winch and the grapple refuse it out loud, "needs the jinker"; cut mode on foot and the processor refuse it, "too thick: saw shed". No other way in can meet one, since each takes only what those hand on.

What M17b builds, **Decided**:

- **The jinker.** `Item::Jinker`, $7,500 at the garage once the tractor is owned (`[shop] jinker_price`), kept in the barn and swapped onto the tractor's rear with Shift near the apron, last in the rear's turn (`Attachment::Jinker`, rear only, `towed` like the trailer). Folded behind the tractor it covers the trailer's front bunk; loaded, it is refused a swap, "unload to swap". `src/jinker.rs`.
- **One giant's log.** With the rear backed to a giant's butt, "hold Shift winch giant": 3 s held (`[jinker] winch_steps` 180) pulls the whole log on, let go and it stays where it lay. The jinker's dolly runs back along the log (`reach_back`), so the log rides with its butt on the tractor's bunk and its top on the dolly, `[jinker] gap` 20 px behind, the dolly following the tractor's path as the trailer's bunks do (`trailer::follow`). Anything but a giant is refused, and a second, "jinker full" (`Event::JinkerFull`). The hint bar says "giant 24.5 m" while it rides.
- **Rolled off on foot.** Beside the log's middle, the logger's X rolls it off sideways, butt level with where it lay on the bunks, 2 cells wide, or the hint bar says "no room to roll off". Until the saw shed (M17c) that is the only way off.
- **In the way.** The jinker and its log block a fall, a put-down, planting, the boom, the log deck and the train as the trailer does; the train waits while any part is over the track.
- **Kept.** A save keeps the jinker on the rear with its log (`Kept::jinker`).
- **Drawn.** The giant's log is drawn as wide as it lies (`cow::draw_wide_log`), over the dolly and the bunk. The test drives the loop from the north landing to the east and the south and back, loaded, and reports each frame the log is drawn over a crown: 50 of 2,736 frames, in five short runs past four trees, left as they are.

M17b also mends the put-down's check for a giant's log, which counted one cell of its width and refused every giant as "edge".

What M17c builds, **Decided**:

- **The saw shed.** `Item::Shed`, $6,000 and 12 pieces of 4 m pine in the warehouse's menu once the jinker is owned (`[shop] shed_price`, `shed_pieces`, `shed_half_meters`), as the barn is. It stands on a fixed lot east of the barn, the shed's 4 by 4 cells and its cradle's 15 by 2 east of it along the road. Bought, the lot is a site at once, the trees on it taken out as felled with their ids kept, as the log deck's are; the logger, the cow, a vehicle, the jinker or wood lying there refuses it, "shed lot not clear". It stands the next morning (`Event::ShedBuilt`). `src/shed.rs`.
- **The bay and the cradle.** The jinker driven into the bay on the road below the cradle, its giant lying along it from butt to tip, the hint bar says "Shift into cradle"; a fresh Shift rolls it in, its butt at the head saw (`Event::LaidIn`). The cradle holds one giant; with one there, "cradle full" (`Event::CradleFull`).
- **The Saw tab.** At the shed's door, empty-handed, `a` opens its menu (`Store::Shed`), one tab, Saw: a row for each length of quarters the giant still has, 2 to 4 m by half meters, "wanted" beside a length an oak order asks for, and its foot "Cradle: giant 23.5 m. Stock 4/18." `a` held on a row works the head saw, 1 s in ten strokes (`[shed] saw_steps` 60, `stroke_steps` 6), let go and the work waits, as the workshop's does; the last stroke takes that length off the butt end and puts 4 oak pieces of it into stock (`Event::Sawn`). With no room for all 4, a fresh press is refused, "room for 4" (`Event::SawRefused`). Under 2 m left, the one row is Ends: 4 pieces of 1 m into stock, the offcut rack first, and the cradle is empty.
- **Oak orders.** Once oak first reaches stock, the board keeps `slots` oak orders under pine's and maple's, 2 to 4 m and 2 to 4 pieces as the others, at $20 a meter (`Species::WOODS`).
- **Kept.** A save stands the shed built, with the giant in the cradle and what is left of it (`Kept::cradle`).
- **Drawn.** `assets/shed.sprites` by `scripts/make_shed.py`: the shed (32 by 40, a steel roof, plank walls, its door open on the head saw), its site, and the cradle's skids, the giant drawn 2 wide over them.

Where M17c differs from the draft: the Saw tab's lengths are rows, picked with up and down, not one row's lengths turned with left and right; the Ends make 4 pieces of 1 m and empty the cradle, whatever under 2 m is left; and the lot's trees are cleared rather than refusing the shed.

What M17d builds, **Decided**:

- **Beams.** With 6 m or more left in the cradle, the Saw tab's last row is "Beam, oak 6 m": the same 1 s at the head saw takes 6 m off the butt and lays one oak beam on the beam rack east of the cradle (`Event::BeamCut`), 4 at most (`shed::RACK`); full, the row says "rack full" and a fresh press is refused (`Refusal::RackFull`). The foot reads "Stock 4/18, rack 1/4." The rack's 4 by 2 cells are part of the shed's lot. A beam is a good, `Good::Beam`, "Oak beam", never made at the bench.
- **The grapple.** At the rack, its jaws empty, a fresh press of its key takes a beam off ("take beam", `Event::BeamGrappled`); held, a beam goes only onto the truck's bed, as a load of goods of its own, one of the bed's 12 (`Event::GoodsLoaded`), or back on the rack ("rack beam", `Event::BeamRacked`), and away from both the hint bar says "beam: truck or rack". It is never set down, put in stock or taken by the station, the mill, the cabin or a kiln.
- **The general store.** A beam is too heavy to lift: unloading at the warehouse leaves it on the bed, and in town its Bed tab row is refused as too heavy. The general store buys it off the bed of the truck parked at its door, $1,000 (`[workshop] beam`), half again on market day.
- **When the oak runs out.** The board asks for oak only while some is still to come (`orders::oak_left`): a giant standing, or oak lying in the woods, on the jinker, in the cradle, in stock, carried, on the sled, the trailer or the truck, in the grapple's jaws or on the station's car. A beam is not oak for the board. Once none is, the oak rows leave the board.
- **The map screen.** Each giant still standing is a dark green dot ringed in ink (`Mark::Giant`), gone when it is felled, and the key says "Giant oak" while any stands.
- **Kept.** A save keeps the beams on the rack (`Kept::beams`); a beam in the grapple's jaws is kept as its log is.

Where M17d differs from the draft: a beam on the truck is a load of goods rather than a piece, so only the general store takes it; the rack's beams are drawn with rects, not a sprite, and a beam in the jaws as a 6 m oak log; and oak gone to the train, the mill, the cabin or a kiln does not keep the oak rows.

What M17f builds, **Decided**:

- **Otto's and Hank's asks.** Once oak is known, Otto asks for 12 oak quarters of 3 m or longer (`Quest::Oaks`, `Want::Longer`, $1,100); once maple is, Hank asks for 8 pieces of 4 m maple, for a boathouse (`Quest::Maples`, $1,950). Each is taken and delivered as any ask (D55, D57), and once done adds its row to the farm's menu for good.
- **The farm's weekly shelf.** `Item::Acorn`, $1,000, 2 a week, and `Item::MapleSapling`, $100, 5 a week (`[shop] acorn_price`, `acorns_a_week`, `maple_sapling_price`, `maple_saplings_a_week`). The menu shows "2 left" on the row; once the week's are bought a fresh press is refused, "more on day 9" (`Event::ShelfEmpty`), and the shelf is full again on the 7th morning after the week's first buy (`shop::Seeds`, `shop::morning`). What is not bought does not pile up.
- **Acorns at a giant's place.** With an acorn in hand, facing any cell of one of the 24 giants' places with no giant standing there, the hint bar says "plant acorn 1"; `a` plants it on the place's 2 by 2 trunk cells, clearing a stump there without the grinder. Anywhere else it is refused, "acorn: where a giant stood"; a giant or a sapling there, as a pine's spot is; the logger on the trunk cells, "step back to plant".
- **Maple saplings on the far bank.** With a maple sapling in hand, a clear cell south of the river (`river::far_bank`) takes one, as a pine's does; anywhere else, "maple: on the far bank". Pine saplings come first where both would do; the cow's planter keeps to pine.
- **Growing.** 30 mornings for an acorn and 12 for maple (`[planting] oak_grow_mornings`, `maple_grow_mornings`), drawn as a young oak or a young maple through the same four frames as a pine. A grown acorn is a giant at its place, felled, moved and cut as the first 24 are; a grown maple is a maple tree.
- **The board and the map.** The oak rows stay while an acorn grows (`orders::oak_left`). On the map screen each growing acorn is a paler green dot (`Mark::Acorn`), and the key says "Young oak" while one grows.
- **Kept.** A save keeps the acorns and maple saplings in hand and the shelf (`Kept::acorns`, `maples`, `seeds`), and each growing tree with its species; a save made before M17f has none, with no version bump.

Where M17f differs from the draft: acorns go only at the 24 giants' places, not on any clear 2 by 2 spot in the hills, so a grown giant keeps its place's id in the save; Hank's ask opens once maple is known, not once maple is first sold on the board; neither ask waits on another; the shelf refills 7 mornings after the week's first buy rather than on a fixed morning; and the grown acorn keeps the id its sapling took, as a planted pine does.

Left for later milestones: the tree shear if wanted (M17e), and the giant's own fall sound, the leaves its fall shakes off and the animals startling from twice as far, which M17a leaves at a pine's.

Turned down: a giant on any existing mover with a bigger capacity, which leaves the new gear nothing to do; giants drawn into `homestead.map`, which renumbers the hills' trees and bumps the save's version; the mill or the station taking a giant; a giant that hangs up, rolls or crushes what it lands on (D2); cutting a whole giant at once into stock.

## D88. Town projects and a bigger town

**Decided in shape** (2026-12-12) by the designer, from "What if we did some quests for the town? Deliver logs to build a church, a small performance stage ect, make the town more full of life. We could add a couple more homes below the current town (just make town "land" bigger, not a new load in ect." Asked to write it up, they answered "Write the draft"; the whole draft is the Claude Doc "Town projects and a bigger town (D88 draft)". Its questions were left unanswered, and at "If not after merging work begin that" the build takes the draft's recommended answers. Built in four milestones, M18a to M18d (plan.md): the bigger town and the stage, then the two homes and the truck down the lane, the nursery, the church. The stage's parts and pay stay *Proposed*, first guesses for the designer to judge.

What M18a builds, **Decided**:

- **The town grows south.** `assets/town.map` is 80 by 41, 18 rows more below the old 23, everything above where it was: the street, the shops, the homes, the square and the truck's row 13. A dirt lane two cells wide leaves the street east of Rosa's home and runs south to row 30. The new land is grass and pines for now: the lots of the homes, the nursery and the church are plain grass until their milestones. A save keeps nothing of the town's map, so no version bump.
- **Projects on the board.** `src/projects.rs`. A project is a building the town wants from several parts at once: logs of a length (`quests::Want`) and the workshop's goods, each a count. The notice board lists the projects posted under the townsfolk's asks (`menu::Notice`), one taken at a time beside the asks' three; a second is refused, "one at a time" (`Event::ProjectRefused`). The row reads the town, the name, its pay and, once taken, how many parts are in. Each has a speaker, who says what it wants while it is taken and thanks the logger for it once framed.
- **June's stage.** `Project::Stage`, posted once the workshop is owned: 8 pieces of 3 m pine, 6 of 2 m and 2 benches, $500 (`[projects] stage_pay`). Its lot is 6 by 2 cells by the pond, fenced, with its own stop for the truck, "The stage", after the farm (`errand::Stop::Stage`; the Drive tab now has eleven rows).
- **Bringing the parts.** On foot, in the zone of 6 by 2 cells before the lot, the hint bar says "Z build stage" with what is still wanted: a fresh press takes the log or the goods in hand, the logs piling east of the lot, the benches set where they will stand. The wrong length, a wood it does not want or goods it has enough of is refused out loud (`Event::SiteRefused`), the hint bar saying "stage needs no 4 m" or "stage needs none". By truck, parked at the stage's stop, the Bed tab's row says "for the stage" and unloads only what it still wants (`BedOffer::Site`), the rest left on; a load too heavy for the warehouse goes there too (`BedOffer::ToSite`). Each is `Event::SiteGiven`.
- **Framed, then standing.** The last part frames it at once (`Event::ProjectFramed`): paid, thanked for by June, drawn as a bare frame. The next morning it stands (`Event::ProjectStood`), drawn whole with its boards, bunting and two lanterns, its benches solid where they stood. June remembers it in her lines for good.
- **Show night.** Once it stands, show night is every seventh day: three days after market day once the market is held, else counted from the day it stood (`projects::show_night`). From 560 s, before dusk, to 700 s the townsfolk go to the stage (`folk::Spot::Stage`, `StageSeat`, `Audience`): June up on the boards, Mabel and Otto on its benches, Hank and Rosa standing before it, and each says a line of it. Its lanterns burn from dusk to dawn every night once it stands.
- **Kept.** A save keeps the project taken, the parts brought, the one framed and those standing with their day (`Kept::projects`); a save made before D88 has none.
- **Drawn.** `assets/stage.sprites` by `scripts/make_stage.py`: the stage, 48 by 36, its fenced lot, its frame and standing.
- **Sound.** Taking one is `paper`, a part given `stack`, framed `bought`, a refusal `refused`; standing is silent at dawn.

Where M18a differs from the draft: the grapple does not yet set a log into the zone; the stage has bunting and two lanterns rather than a striped canopy; two of the folk sit on the benches and two stand, with June on the stage; only the pay is in tuning, the parts are in code; and the lane ends at row 30 until M18b turns the truck down it. The bench sitters face the viewer, with their backs to the stage, since the sitting frames only face down: for the designer to judge.

What M18b builds, **Decided**:

- **The truck down the lane.** The lane is a road for the truck now: from the street it turns at the lane's head (`errand::lane_turn`, the map's `lane_turn`), drives down the lane facing down to a stop, and back up the same way, never across the grass. Two stops on the lane, "Lane, west" and "Lane, east" (`Stop::LaneWest`, `LaneEast`), after the stage; the Drive tab has thirteen rows. Parked on the lane, the logger gets out on the side of the home it serves. The trailer follows down the lane as it follows along the street.
- **Rosa's two homes.** `Project::HomeWest` and `HomeEast`, each 10 pine logs of 4 m and 4 of 2 m, $500 each (`[projects] home_pay`), Rosa speaking for both. The first is posted once the stage stands, the second once the first stands. Each lot is 5 by 3 cells either side of the lane, fenced with its sign, framed by its last log and standing by morning, like the stage. A home's logs pile on the side away from the lane.
- **New neighbours.** The morning after a home stands, its neighbour moves in (`projects::moved_in`): Nell, June's old pupil come back to farm, in the west home, and Teo, Rosa's grandchild and a carpenter, in the east. Before then they keep out of sight. After, they keep a day of their own about the square like the five, sit at show night before the stage, and light their windows at dusk. `folk::Who::ALL` is seven.
- **Their asks.** Each has a chain of two on the board once they have moved in (`quests::posted`): Nell's 4 fence posts for her hens ($450), then a maple table for her farmhouse ($750); Teo's 6 pine logs of 4 m ($360), then 2 maple chairs ($600). The truck takes them to the lane's stops.
- **Drawn.** `scripts/make_stage.py` writes `home_lot` (the lot and the bare frame) and `lane_home` (standing, the red home's shape, the west in fresh pine boards and the east painted green) to `assets/stage.sprites`; `scripts/make_folk.py` adds Nell, in red with a sunhat, and Teo, in a carpenter's apron.

Where M18b differs from the draft: the homes' parts are logs only, without a shelf of goods to furnish them; the neighbours walk to the square from their door along the lane like the five, with no errand of their own on the lane; and the homes share the town's window places. Their asks, pay and looks are first guesses, *Proposed*, for the designer to judge.

What M18c builds, **Decided**:

- **Hank's nursery.** `Project::Nursery`, a glasshouse and a bed of seedlings by the pond, east of the lane: 12 pine logs of 4 m, 8 maple of 4 m and 12 oak quarters of 3 m or longer, $2,500 (`[projects] nursery_pay`), Hank speaking for it with Otto in his lines. It is posted once the east home stands and both maple and oak have reached stock (`projects::posted`). Its lot is 9 by 5 cells with a path to the lane, and the truck serves it from "Lane, east", the east home's stop, so the Drive tab keeps its thirteen rows. The maple and the oak go on the truck; the pine can be carried.
- **Its door sells the seeds.** Once it stands, its door is a shop like the shopfronts (`Store::Nursery`, `town::door`): "NURSERY", selling the acorns and maple saplings in the farm's place (`shop::seller`), with D87's prices and weekly shelf unchanged. It sells both whether or not Otto's and Hank's seed asks were done, and from then on those two asks are no longer posted (`quests::posted`).
- **Its bed shows the week.** Standing, its bed holds nine pots of seedlings while neither shelf waits for its morning, three in the days just after a week's first buy, and six once the shelf's morning is three days off or less (`projects::bed`, `BED_FEW`, `BED_SOME`, `BED_FULL`).
- **Drawn.** `scripts/make_stage.py` writes `nursery` to `assets/stage.sprites`: the fenced lot, the bare frame, and standing in three frames for its bed.

Where M18c differs from the draft: D87's seed asks were built first (M17f), so the draft's "either order" holds: the shelf starts at the farm by Otto's and Hank's asks, and moves to the nursery when it stands, keeping the week's count, while the asks, which would only open what is open, leave the board. Someone who took one of them before the nursery stood can still finish it, and their thanks still name the farm. Hank speaks for the nursery alone, since a project has one speaker. The parts and pay are first guesses, *Proposed*, for the designer to judge.

Left for later milestones: the church (M18d), and the grapple at a lot.

What M18d builds, **Decided**:

- **Mabel and Otto's church.** `Project::Church` at the lane's end, south of the homes: 24 pine logs of 4 m, 8 maple of 3 m, 4 benches for its pews and 2 oak beams for its roof, Mabel speaking for it. It is posted once the east home stands and maple is known (`projects::posted`). Its lot is 9 by 4 cells west of the lane's end, with a yard before its door, and the truck serves it from its own stop at the lane's end, "The church" (`Stop::Church`), so the Drive tab has fourteen rows. Mabel pays $4,500 (`[projects] church_pay`).
- **Maple for the beams without the saw shed.** Until the saw shed is built, two 6 m maple logs stand in for the oak beams (`projects::CHURCH_MAPLE`). Once one kind is brought, the church keeps asking for that kind (`projects::wants`), so a beam or a long maple log already on its pile is never wasted.
- **The bell, the town's share.** The town buys the bell: $1,000 (`[projects] church_bell`) is handed over with the last part, out of what Mabel pays, and the last part is refused until the logger has it (`projects::fee_short`, `BedOffer::FeeShort`, the hint "bell: short $N"). Standing, the bell rings three strokes at dawn and at dusk (`projects::step`, `Event::ChurchBell`, the sound `church_bell`).
- **The town's morning.** The morning it stands, Mabel and Otto say their vows again before its door, forty years on, with everyone else in its yard (`folk::Spot::Vows`, `Yard`). After that the town gathers in the yard on a morning every seventh day, and once the market is back, two days after show night, never on market day itself (`projects::church_day`). Each has a line for the vows and one for an ordinary church morning (`projects::church_line`).
- **Drawn.** `scripts/make_stage.py` writes `church` to `assets/stage.sprites`: the fenced lot, the bare frame, and the white church with its bell tower.

Where M18d differs from the draft: Mabel speaks for the church alone, since a project has one speaker, with Otto in her lines. Its lot is 9 by 4 cells with a yard of two rows before it, not 9 by 7, so it fits west of the lane's end with the yard on open ground; the bell tower stands over its east end. It waits on maple being known as well as the homes, since its parts want maple. It has a stop of its own, because the homes' stops are too far up the lane to serve it. The draft left the gathering's day open; it is every seventh day from the morning it stood, moved to five days after market day once the market is back, so it never meets market day or show night. The bell's $1,000 is taken with the last part, which waits until the logger has it on hand, rather than brought as a part of its own. The parts, the pay and the bell's price stay the draft's first guesses, *Proposed*, for the designer to judge.

Left for later milestones: the grapple at a lot.

Turned down: a second town map loaded below the first, which the designer ruled out ("not a new load in"); one project a week whatever the logger does; parts that may be any length, which leaves the sawing nothing to weigh.

## D89. Tips for the giant oaks' chain, and a notice when something new goes on sale

**Decided** (2026-12-12) by the designer, from "Can we do a pass on the UI / UX / possibly needing to explain new mechanics with simple UI hints or something", then "Build the first slice" of the review's proposal: one-time tips for the oak chain, hints that say where to buy what is missing, hints that show up just before a key works, and a notice when something goes on sale. Built as one slice on its own branch; the gamepad's missing Shift and the engine are left alone.

- **One-time tips.** A band just above the hint bar (`tips::BAND`, y 158 to 169) shows a tip for 5 s (`[hud] tip_seconds`), tagged "tip" in the draw list, keys in the hint bar's key color. Each shows once in a save's life (`Kept::tips`), in turn: the chainsaw bought, "Giant oaks in the hills: Enter map"; the jinker bought, "Shift at the barn puts the jinker on"; driving with the jinker on and empty, "hold Shift at a giant's butt to winch"; loaded with the shed built, "Shift by the shed's cradle lays it in"; a giant in the cradle, "Z at the shed's door to saw it". A tip is marked seen when it is queued, so a load never shows it again.
- **New on sale.** The first step of a game or a load notes what is on sale without a word; after that, each thing that newly goes on sale gives one notice per shop, "New at GARAGE: Jinker", or with more than one, "New at GARAGE: 5 things", the shop named by its sign ("warehouse" at home). It is not kept in the save: a load notes what is on sale again.
- **When neither shows.** Not over the map screen, a talk, sleep's fade or the trip, and the clock waits while one is covered. With the hint bar off (`[hud] hints`) or `[hud] tips = false`, none shows and the queue is dropped; what was seen stays seen.
- **Where to buy it.** A refusal for gear not owned names the shop: "needs the chainsaw (TOOLS)", "needs the jinker (GARAGE)", "needs saw shed (warehouse)" (`giants::Refusal::hint_in`). On foot at a giant's log the bar asks for the jinker, then the shed, before its old two hints.
- **Near misses.** With the jinker on and empty within 24 px of a giant's log but not at its butt, the bar says "back up to its butt" (`jinker::near_log`); loaded, near the shed's bay but not in it, "line up along the cradle" (`shed::near_bay`).

Where it differs from the review's proposal: no line from Otto pointing to the hills, since `folk.rs` and `townsfolk.md` are being changed on the town's branches; the Shed's "too thick" refusal beside the processor's "X get out" is shortened to "needs saw shed (warehouse)" to fit the bar.

Left for later: tips for the earlier gear (the cow, the truck, the barn's attachments), Shift on a gamepad, and a way to show a seen tip again.

## D90. The garden: paths, flowers and a fountain, bought only to make the place your own

**Decided in shape** (2026-12-12) by the designer, from "Can we also add some more cosmetic items? Pathways, flowers, ect. Nothing to make you money, just to make the place your own and be a bit of a money pit." The agent chose the goods, the stores and the prices; the prices stay *Proposed*, first guesses for the designer to judge in `[shop]`. This revisits D70's turned-down "new decorations bought ready-made in town": those were goods the workshop could make and sell; these are goods it never makes and nobody buys back, so the money spent on them stays spent.

- **Ten goods, never made and never sold.** Three paths (gravel, stone, brick), three beds of flowers (tulips, daisies, bluebells), a shrub, a garden gnome, a bird bath and a fountain. Each is a `Good` (`garden::GOODS`) with no recipe and no pay: the Make tab and the general store leave them out.
- **Where, and at what.** The farm sells the flowers and the shrub; the hardware store the paths, the gnome, the bird bath and the fountain, each as a pack bought again and again (`Item::Garden`, `garden::Pack`): gravel path 8 for $40, stone path 8 for $160, brick path 8 for $240, each bed of flowers 4 for $80, shrubs 2 for $150, a gnome $250, a bird bath $600, a fountain $6,000.
- **Kept in the warehouse, apart.** A pack bought goes to the warehouse with no limit (`World::garden`), not onto the 12-slot shelf, and is listed on the Stock tab after the goods. `a` takes an armful into the arms (paths 8, flowers 4, shrubs 2, the rest 1), never onto the truck's bed; in the zone, Z puts a garden armful back whole.
- **Set down, picked up and put back as D70's are.** `b` sets one down where its ghost shows, `a` held lifts it. A bed of flowers takes two cells side by side, big enough to tell tulips, daisies and bluebells apart; a shrub, a gnome and a bird bath one cell; the fountain two by two, solid on their ground's look-alike kind as D70's.
- **Paths are walked on.** A path's cell is a walkable kind of its own (`path_stone`, `path_brick`, `path_gravel`), drawn as a tile over the ground it was laid on, and that ground again once lifted. The logger, the vehicles and the animals walk over it. Nothing else is set down on a path, and the barn, the workshop, the saw shed and the station are not raised over one (`decor::standing`). Facing a path, a held `a` lifts it only once nothing else ahead wants `a` (`decor::press_flat`, late in the step), and the hint bar says "hold Z pick up path".
- **A little life.** A bird visits a bird bath by day as one visits a birdhouse (D70); the fountain's water runs, two frames.
- **Kept.** A save keeps the garden in the warehouse and an armful carried (`Kept::garden`), and each one set down with its cells; a save made before D90 has none, with no version bump.

Turned down: making them at the bench, which would make them pay; putting them on the shelf, which would crowd out the goods for town; paths drawn by the ground's ranks, which seams with every neighbour; a path that blocks, which defeats a path.

## D91. The push mower and the riding mower: grass mown neat for a week

**Decided in shape** (2026-12-12) by the designer, from "Let's also add a push mower and a riding mower. If you mow grass it looks more clean cut for a week." The agent chose where they are sold, the prices, the spots and how mowing works; the prices, the week and the riding mower's speed stay *Proposed*, first guesses for the designer to judge in `[shop]` and `[lawn]`.

- **Where, and at what.** The hardware store sells the push mower, $350; the garage sells the riding mower, $2,500, once the push mower is owned. Each is bought once and delivered home at once to a spot of its own on the grass by the west road (`mower::PUSH_SPOT`, `RIDING_SPOT`), kept clear of trees, saplings, decorations and falls from the start.
- **The push mower is pushed.** It is 16 pixels long with a grass bag, its deck 14 by 7, and mows every cell whose middle its deck covers, so it cuts up to a trunk the logger stops short of. Facing it, Z takes the handle (`Event::MowerTaken`); the logger walks at the loaded pace with it a cell ahead, and X lets go where it stands (`Event::MowerLeft`). Its hands are full meanwhile, and the trip to town is refused ("mower stays home", `Burden::Mower`).
- **The riding mower is driven** as the tractor is (`truck::travel`): Z beside it gets on, X gets off beside it, 90 px a second, half again a walk. Its deck mows the cells under it, two rows wide.
- **Mown grass.** Only the ground kind `grass` is mown; the cell stays grass, so nothing else changes, and a stripe is drawn over it, light mown going right or down and dark going left or up, as a striped lawn looks (`lawn::Lawn`, `Mown`). Each stripe is textured, the light one toned down from the lightest grass, and fades into the unmown grass beside it over two pixels (`lawn::EDGE_TAG`), at the designer's "Fix those three". Mown again, its week starts again; the seventh morning after it was last mown it has grown back (`[lawn] days`).
- **In the way, not solid.** Like the truck, neither mower stops the logger; a tree does not fall on one, nothing is put down, planted or set down on one or its spot, and the train waits for one on the track.
- **Kept.** A save keeps where each mower stands, let go, and the mown cells; a save made before D91 has neither, with no version bump, and a mower bought with no place kept stands at its spot.

Turned down: a mown cell as a ground kind of its own, which every check for grass would have to know; the mower solid to the logger, which would trap them against it; mowing the yard's dirt and the paths; taking a mower to town.

## D92. Three save slots and the engine's title screen

**Decided** (2026-12-11) by the designer, at "Build it", of the engine's A147 (save slots and a title screen), which names this game. Built on the branch `save-slots` as D87 and renumbered D92 when merged into `main` on 2026-12-12.

- **What.** `Game::SLOTS` is 3. The shipped player opens on the engine's title screen: `Continue`, the slot slept in last; `New game` in an empty slot, or over a full one after `Sure?`; `Load` and `Delete`; `Sound`; and `Exit` on the desktop. Esc's menu gains `Quit to title`, after `Sure?`, since a day not slept through is lost.
- **A slot's line.** `summary` is the day the save wakes to and the money, `Day 12, $340`, with how long ago it was saved under the list.
- **The save that was.** The one save a player had is carried into slot 1 at the first launch, by the engine. `Kept` and its `version` are unchanged: sleep stays the one way to save (D50).
- **Checked.** The game's tests, which check each save loads and saves the same on every step, and a test of the line. Not in the window or a browser, which is the designer's.

Turned down: a title screen of the game's own, since game code reads and writes no file and could not list or delete a slot.

## D93. Headlights through lamp light: the cap moves into the engine

**Decided** (2026-12-11) by the designer, at "Make the fix", after a player's report, "Lighting appears to have collision with other light. The tractor's light will get blocked by lamppost lights", and the agent's diagnosis. This changes D80's cap, not its aim.

- **The bug.** D80 put each light down through `Lights`, the later giving way to the earlier, and cut a light that would pass the cap into 16 cones, each shortened and dimmed to fit. The headlights go down after the lamps, so where a lamp post's pool reached into the beam, the cones toward it were cut short: between two lamp posts the beam shrank to a sliver, as if the lamps blocked it.
- **The fix.** The engine's light layer now has a most (its A148): `d.lights_max(ambient, max)` holds each channel of every pixel's light at `max` over the ambient where the layer closes, however many lights fall on it. `clock::draw_lights` opens the layer that way at `light_max` and puts every light down whole (`lights::put`). The cap is as exact as before, no pixel past one full light over the ambient, and no light gives way: under a lamp the lantern adds nothing past the lamp, and the beam runs through a lamp's pool to its whole reach.
- **What went.** `Lights`, its sectors, its copy of the engine's falloff, bands, dither and cone test, and `[clock] light_sectors`. `src/lights.rs` keeps `Spec` and `put`.
- **Checked.** `tests/lights.rs` `the_headlights_keep_their_whole_beam_between_lamp_posts`: the tractor at midnight between four lamp posts set as the player had them; every pixel the beam lights alone it lights between them, none darker. It fails on D80's code. The cap's tests round a lamp post and in the square pass unchanged.
- **The engine.** Built with the engine on its branch `light-max` (A148). Merged into `main` on 2026-12-12 with the engine pinned at its `main` (b9df0d7), which holds A147, A148 and A149; built as D88 and renumbered D93 then.

Turned down: drawing the headlights before the lamps, which cuts the lamps' pools instead; leaving the headlights out of the cap, which brings back the doubled light D80 fixed.

## D94. Button names that follow the device, and the engine's hint bar

**Decided** (2026-12-12) by the designer, "Build it", after asking whether the engine should have a tutorial system and hearing the agent's lean: the engine's first piece of one is button names that follow the device and Logger's hint bar made shared, tried here first. Built on the branch `buttons-hints` as D89 and renumbered D94 when merged into `main`, after the town (D88), the tips (D89), the garden (D90) and the mowers (D91) had taken those numbers.

- **What.** The hint bar names the buttons for the device the player pressed last: "Z chop  X drop" at the keyboard, "A chop  B drop" on a pad, "Enter map" and "Start map", "Enter/X close" and "Start/B close". The game writes the engine's marks, `{a}`, `{b}` and `{start}` (its A149), and the window names them; each mark's two names are the same length, so the line is as wide on either and nothing moves when the player picks up a pad. Shift (the tractor's rear, D64, the planter's row, D73) and the arrows are written as they are. The tractor's description in the garage says "Hold {a} at a tree", named the same way, and the menu wraps it by the name's width.
- **The tips' band (D89)** is an engine `HintBar` too, `tips::TIP_BAR`, so a tip names its buttons as the bar does.
- **The bar is the engine's.** `hud::BAR` is the engine's `HintBar` in Logger's place and colors, with the menu's `<>` and `^v` spare as before, so `fit`, the single-space gap (D81) and the drawing are the engine's. `hud::hints` and every hint in it are as they were. `hud::line` gives the keyboard's names, so the tests read as before.
- **Checked.** The game's tests on the branch, the bar's test also naming the buttons for a pad. Not with a pad in hand.

This takes back D25's "Turned down: the buttons' own names, A and B", for a player on a pad, and D84's "The hint bar still names the keyboard's keys".

## D95. The first day's lesson, on the engine's lessons

**Decided** (2026-12-12) by the designer, "Work on all those" and "Yes, start them", of the agent's list that had lessons kept per save slot as the next piece of the tutorial system after D94. Built on the branch `lessons`, with the engine on its branch `lessons` (its A150), and merged into `main` the same day on the designer's "Merge them", with the engine pinned at its `main` (d386216).

- **What.** A new game, on its first day with nothing felled, carried, stocked, earned or bought, starts the first day's lesson: one thing at a time in the tips' band, with an arrow over where to go. "Z at a pine to chop it down" (the nearest pine, giants left out), "Z at the trunk to cut it in two", "hold Z at a piece to lift it" (the nearest piece), "Carry it to the warehouse door" and "Z at the door, then fill an order" (the door, while the menu is shut). The buttons follow the device as the bar's do (D94).
- **Done when the world shows it.** Each step is done by what lies in the world, a stump or a trunk, a cut, a piece carried, stock, money, so a player who knows the way is never held back, and one who does a step early skips the ones before. The lesson ends at the first money and never shows again in that slot.
- **Kept in a save.** The progress is `World::lessons`, kept in `Kept::lessons`, so each save slot keeps its own; a save from before has none begun, and since it is past its first day, none starts.
- **Where it shows.** In the tips' band, `tips::TIP_BAR`, tagged `lesson`: a tip that shows takes the band first and the lesson comes back after it. Nothing shows under the map screen, in a talk, asleep, on the trip or in town. The arrow is the hint bar's yellow on its ink, tagged `lesson`, at the view's edge, pointing out, when the place is off screen. The hint bar still says what the buttons do where the logger stands.
- **Off.** `[hud] lessons = false`, or the hints off, and nothing starts or shows.
- **Checked.** `tests/lessons.rs`: a new game on its first step with the arrow drawn, each step done by the world, a step done early, the progress through a save and a load, a game past its first day, and the switch off; each step's line fits the band, checked in `check_invariants`; the game's other tests. Not played in a window.

Turned down: steps that wait for a press, which hold back a player who knows the way; a box that stops the game to explain; and lessons for the later tools, which wait until the first day's has been played.

## D96. Seasons: the year from winter, frozen ground and a wet fall

**Decided** (2026-12-13) by the designer, "ok lets add the seasons (docs/seasons-draft.md). lets make the games first season be winter. for fall, lets add some light rain and some puddles ect and darker dirt to make it feel like you should be moving slower. maybe just 70% slower instead of 50% for now. also, lets have the player have a different outfit (not customizable) each season to fit it. no growing or planting allowed in winter (say ground is to hard)". Built as the draft's M19a with those answers; M19b and M19d stay *Proposed*.

- **The draft's questions, answered.** 1: seasons of 7 days, the default. 2: winter stops growth, the default. 4: a new game starts in **winter**, not spring. 8: planting in winter is **refused**, "ground too hard to plant", not allowed to rest. 9: fall's rain changes play, slowing the walk on wet ground, the designer's call. 3, 5, 6 and 7 wait for M19b.
- **"70% slower instead of 50%"** was read as 70% of the walk's speed, where the draft's spring mud was 50%. The walk keeps whole pixels on an even beat (D21), so it is 40 pixels a second, 2 in 3 steps, 67%: 42, the exact 70%, would stop for a step 18 times a second and shake the camera. Tunable as `[seasons] fall_speed`.
- **What fall slows.** The logger on foot, on grass, dirt and the ford (`seasons::WET`), and not on gravel, paving, the bridge or a path, so the roads earn their keep, as the draft's mud did for the truck. The draft's mud slowed only the truck; the designer's words were "you should be moving slower", so the vehicles are left as they are.
- **The year's order.** Winter, spring, summer, fall from day 1, `(day - 1) / days % 4`, so a save needs nothing and an older save opens in the season its day falls in.
- **The look.** The ground is one layer graded by season (the engine's `grade`); snow is cream at the light end of the stone ramp, `ramp stone o p q w`, so shadows on snow step down to stone. The trees are sprites of their own per season, `assets/seasons.sprites`, written by `scripts/make_seasons.py`, because the maple's crown shares the grass's keys: a grade per tree would cost a layer, a copy of the canvas, each. The logger's clothes are a grade of their sprite in a layer, one a frame. Winter's maples are brown with snow on top, a stand-in until bare maples are drawn by hand (M19d); a try at gaps for twigs read as basketwork and was dropped. The giant oaks keep their leaves.
- **Starts and tests.** The starts that plant (`planting`, `planter`, `planter_yard`, `regrow`) begin on spring's first day (`scenarios::in_season`), and `plant_spot` looks for grass as in spring; the other starts stay on day 1, winter. Starts `winter`, `spring`, `summer` and `fall` show each look. Tests about the summer sled set summer.
- **Not built.** A sound at the season's turn (the notice is silent), rain's sound, the animals by weather.

Turned down: a speed of exactly 70% (shakes the camera); slowing the truck and the tractor in fall (the designer spoke of the logger); spring first (the designer chose winter).

## D97. The train runs on charcoal: no coal, no pickup

**Decided** (2026-12-13) by the designer, of the draft's M20: "lets also make the train not pick up anything at all without charcoal. i think that is the right call". Built in the same session as D96.

- **What.** A coal bin at the station, `Station::coal` in trains, `[station] coal_trips` 10 a bag and `coal_bags` 6. A train north that takes logs off the car burns a trip. With the bin empty a train never stops for the car (`rail::run`'s `loaded` asks `station::coal`), so the car's logs wait, where the draft's default had the train take them home at half speed. Question 10 answered: no pickup.
- **Filled** from the arms, `a` in the zone with charcoal (`station::fuel_from_arms`), or off the truck's bed with the logs it unloads there (`fuel_from_truck`); as many bags as fit, `Event::CoalTipped`, and a full bin `Event::CoalFull`, heard as a refusal. Question 11: a new station comes with a bag; a station in an older save gets one on load (`Kept::station_coal` none).
- **Shown** as the bags in a row inside the zone's top edge, the hint bar in the zone ("coal 10", or "no coal" with the train's time left out), "Z coal bin 2/6" with charcoal at hand, and a tip the first time logs wait on the car with the bin empty (`Tip::Coal`). Question 12: 10 trips a bag and 6 bags, first guesses. Question 13: the passing trains unchanged.
- **Checked.** `tests/coal.rs`.

Turned down: half speed with no coal (the draft's default), at the designer's word; a map-screen mark for the bin, left for later.

## D98. A week's sales at the general store, more seeds, and the store by the square

**Decided** (2026-12-13) by the designer: "lets up the amount of seeds you can buy a little to allow more planting. also, seems like everyone is building table for money fast. lets slightly up the price of goods, but make it where you can only sell up to 5 of each each week or something. can we also move the general store to farther into town? people just go into town, sell, and leave without enjoying it". Built on the branch `store-week`.

- **Seeds.** The farm's (and the nursery's) shelf holds 3 acorns a week, from 2, and 8 maple saplings, from 5 (`[shop] acorns_a_week`, `maple_saplings_a_week`).
- **A week's sales.** The general store buys at most `[workshop] sell_a_week`, 5, of each kind of the workshop's goods a week, as the farm's shelf of seeds: a kind's week begins with its first sale and is over 7 mornings later (`workshop::Sales`, `left_to_sell`, `morning`), kept in a save (`Kept::sales`). The sixth is refused out loud (`Event::SaleRefused`), kept in the arms or on the bed; the Sell tab's row says how many are left, and the hint bar "more on day N". Charcoal (D86) and oak beams (D87) are left out: the kilns make a dozen bags a night at $20, and beams are few and heavy.
- **Pay.** Every workshop good pays a fifth more, rounded to $5: a table $600, from $500. With D62's two and a half times its wood, a good still pays best, but five tables a week is $3,000, not as many as the maple holds.
- **The store's place.** It swaps places with the farm, the westmost shopfront, beside Rosa's home and the stage before the square; the farm, the hardware store and the garage each move one east. The truck's Drive tab lists the street's stops east to west as before: the garage first.
- **Checked.** `tests/workshop.rs`: five of a kind sold and the sixth refused, another kind's own five, charcoal and beams without a limit, the week kept in a save and over on the seventh morning; the store west of the other shops and nearer the square than the way in, the truck's stops in order.

Turned down: a cap on all goods together, which would cut a week of birdhouses as short as a week of tables; a store that pays less for each sold, harder to read in the menu; and the store beyond the square, where there is no room for its footprint without moving the homes.

## D99. The town's project on the map screen, and a sign on every lot

**Decided** (2026-12-13) by the designer, after a player's "the instructions for the new buildings don't show up": "Yes, build 1 and 2", of four things proposed. The map screen listed the townsfolk's asks taken and never the town's project taken; the five lots stood fenced with a blank sign from the first day and answered nothing; and what a project still wanted was written nowhere, the board's note giving the whole of it and its row only a count.

- **On the map screen.** The project taken is the first entry of the list under the town's box: its name with how many parts are brought, "Stage 3/16", and under it a line for each part it still wants, a kind of part all in leaving the list, and the church's bell last, in red while the money is short of it (`overview::entries`, `projects::parts_left`).
- **A list that scrolls.** Three asks already filled the room between the town's box and the key, so the list now shows as many entries as fit whole (`room`, `listed`), and with more, `up` and `down` move it an entry at a time (`Overview::scroll`, `last_scroll`), the heading ending in `^` and `v` where there is more and the hint bar saying "^v more asks". It opens from the top each time, the project first.
- **A sign on every lot.** In the zone before a lot that does not yet stand, `a` reads its sign in the talk box, titled "Sign" (`folk::Listener::Lot`, `Say::Sign`, `projects::lot_at` and `sign`, `Event::ReadSign`, heard as the board is): "Town lot, kept for a stage. Watch the notice board." before it is posted; "June wants a stage here. Take it up at the notice board." once it is; "To bring: 7 pine 3m, 6 pine 2m, 2 benches." once taken, no part broken over the box's two lines; and "Every part is here. It stands by morning." framed. The hint bar says "Z read sign". With a part of the project taken in the hands `a` still brings it, and at the parked truck `a` is still the truck's. No one stops to face the logger for a sign's words.
- **Checked.** `tests/overview.rs`: the project first with its parts, a part brought and a kind all in, the bell's red, ten lines scrolled over the key and back. `tests/projects.rs`: the sign through a lot's whole life, every sign of every project in two lines of the box with and without the saw shed, and every lot's zone stood in.

Turned down: the asks cut to a line each to make room, which drops what each one wants; pages turned with `a`, where the menu already scrolls with `^` and `v`; the parts written on the hint bar, too long for it; and a sign that names what is planned only once posted, which leaves four fenced lots saying nothing for most of a game. Not built yet, the other two proposed: the mill's, the station's and the bridge's words shown at their signs, and a tip when a building is first bought.

## D100. A building bought on a lot not clear is roped off, and begins when it is

**Decided** (2026-12-13) by the designer: "when someone starts a new building, even if it is \"covered up\" by trees cosmectics ect, could we \"rope it off\" and then it doesnt start building till you clear it?", and "continue" to the way proposed. Until now a building with anything on its lot was refused, the hint bar saying only "barn lot not clear": not where the lot is, nor what is on it.

- **Bought all the same.** With the money, and the barn's or the saw shed's timber in stock, the purchase goes through whatever is on the lot (`shop::buy`): the money and the timber are taken at once, and the lot is roped off (`World::roped`, `roped::rope`, `Event::LotRoped`). No refund: the lot is the logger's to clear. Short of the money or the timber it is refused as before.
- **Not owned yet.** A roped building is not among what is bought: no site, no Make tab, no tractor on sale, no flatcar coupled. The shop's row reads "roped off" in place of its price, and `a` on it does nothing (`menu::Offer::Roped`); at the station's or the mill's sign, the same (`station::Offer::Roped`).
- **It begins of itself.** Each step, a roped lot with nothing in its way begins as its purchase would have (`roped::step`, `begin`, `Event::LotCleared`, heard as a purchase): the barn's and the shed's site, to stand the next morning; the lean-to, the big kiln, the station, a flatcar and the mill at once.
- **What is in the way** is what kept the purchase off before, each building's own `blocker`: the logger, the cow, a vehicle, wood lying there, a standing tree, a sapling, or something set down, which is picked up as ever by holding `a` (D70). The hint bar names the first of them and what to do, "barn: fell the tree", on the shop's row, at the sign, and on foot within a cell of the rope when it has nothing else to say (`roped::hint`, `near`); a line in the tips' band says so once at the purchase, "Clear the barn's lot and it builds" (`tips::Note::Roped`).
- **The rope.** A dashed line of red and cream round each box of the lot, flat on the ground, with a stake at each corner (`roped::draw`, tag `rope`).
- **Nothing more goes in.** A sapling is refused in a roped lot (`planting::Refusal::Roped`, "roped off for a building"), a good set down (`decor::kept_clear`), and a log put down (`haul::put_blocker`). A tree may still be felled across it: its trunk is then what is in the way.
- **Which buildings.** All that had a lot to block: the lean-to, the barn, the big kiln, the saw shed, the station and its two flatcars, and the mill (`roped::ITEMS`). The shed's and the mill's own clearing still takes their trees.
- **In a save.** `Kept::roped`; a load puts the lots back roped, the timber already gone from the stock.
- **Checked.** `tests/roped.rs`: the barn bought with a sapling on its lot, the rope, the row and the hints, the lot cleared and the barn begun and standing by morning, a truck parked on it, what is refused in it, and a save. `tests/workshop.rs`, `tests/kiln.rs`, `tests/shed.rs`, `tests/station.rs` and `tests/tractor.rs` hold each building's own case. Start `roped`.

Turned down: taking the money only once the lot is clear, a purchase that could then fail later for want of it; a refund for a lot given up, a way to park money and timber; beginning only at morning, a day's wait for stepping off a lot; and a rope drawn over the trees, which reads as lying on their crowns.

## D101. Fishing, the book, feeders and binoculars

**Decided** (2026-12-13) by the designer: "Could we add fishing to the game? and maybe a way to \"spot\" different creatures with binoculars or something. or put feed down for them (you can't grow corn, but maybe you could buy it from a store). or different items for different animals. i was thinking we add a \"collection\" book (new tab with map) that you can discover all types of animals. i would say for now, fishing is just catch and release", and, to the agent's shape of it in three slices, "build it all". Built on the branch `wildlife-book` in its own worktree, `../clanker-logger-wildlife`, because another session was editing the main folder; that session's work took D99 and D100.

- **The book.** Two pages beside the map on the map screen, Animals (18) and Fish (12), turned with left and right, a row picked with up and down, the animals' list of 14 rows scrolling to keep the row picked in view. An entry is "???" until found, with a hint of where and when to look either way; found, it has its picture, the day it was first found, how many since, and a fish's longest. Kept in a save (`Kept::book`). The first find is told above the hint bar, and once, where the book is.
- **Watching, not passing.** An animal goes in only when the logger watches it: sitting on a seat (D70), waiting on a line, or through the binoculars, with the animal calm and in view for `[book] watch`, 2 seconds. At night it must stand in the lantern's light or a lamp post's. Each animal counts once. The owl, never seen (D37), is found by its hoot heard while watching. Walking past finds nothing, so the woods' 200 animals do not fill the book on the first walk and no earlier test hears of it.
- **Fishing.** A rod at the hardware store, $60. Facing water with empty hands, `a` casts up to `[fishing] cast` cells out; the logger stands; after 4 to 11 seconds the bobber dips and `a` within 1.2 seconds lands the fish. A card shows it and its length, and it is let go: nothing is kept, sold or carried, so it touches no balance. A bite missed gets away and the line stays out. No tension meter, no bait, no stamina (D10). What bites is by the water (the pond, the river, the town's pond), the season, the part of the day and the rain, each fish with a weight; something always bites at home. The town's pond holds one fish, Old Whiskers, who bites only from dusk, when Hank has gone home. The waits and the fish come from a hash of the clock, not an `Rng`, so the orders' draws are left alone.
- **Feeders.** A bird feeder ($120), a salt lick ($90) and a corn trough ($150) at the farm, garden goods (D90) set down as any decoration. They are fixtures that never run out: feed that is used up would be upkeep (D10), and corn the logger cannot grow would be a second economy. A feeder brings cardinals, a trough turkeys by day and raccoons from dusk, a lick the white stag at dawn and the morning's first minute; so many for each one set down, up to three. The common animals near one wander to it. Their animals leave when it is picked up.
- **Nine more animals.** A squirrel in the woods; a duck on the water, a heron at its edge and a bear in the giant oaks' hills, none of the three in winter; a moose on the far bank, drawn to a lick there; and the four a feeder brings. The moose, the bear and the stag are wary: shy from 120 pixels, and of a seated logger too.
- **One for each season.** At the designer's "can you also add some animals for each season maybe?": the snow hare in winter, on grass anywhere; the fawn in spring, in the woods and clearings; the turtle in summer, at the water's edge; the wild goose in fall, on the water. Each is about in its season alone (`Kind::season`, `animals::want`), leaves out of view when the season turns as the night's leavers do, and is found as any other, so the book takes a year to fill. The hare and the fawn come to a trough as the rabbit and the deer do.
- **Binoculars.** At the hardware store, $150. `b` held on foot at home with empty hands, from a fresh press, raises them after a fifth of a second: the logger stands, the view swings 150 pixels ahead the way they face (80 up or down), and the arrows turn them. They are how a wary animal is watched without a long wait at the view's edge.
- **Checked.** `tests/fishing.rs`, `tests/book.rs`, `tests/feeders.rs` and `tests/glass.rs`; the starts `fishing`, `fishing_river`, `fishing_town`, `feeders`, `watching`, `menagerie`, `glass` and `book`.

Turned down: keeping or selling fish, a new income beside wood in a game about wood; a reel-in minigame, a second skill test in a game with none; corn that is eaten and bought again; an entry for walking past an animal, which would fill four entries in the first minute; photographs, a camera mode with no use but this; and calls for the new animals, left for when recordings are picked (D37).

## D102. Playtest fixes: the saw shed's yard, prices, the binoculars and the townsfolk's shirts

At the designer's playtest of 2026-12-13: "you can't walk in the dirt beside it even when it is empty. something is invisible blocking it", "it takes a few days to build it, can we make it more obvious so people know?", "make the chainsaw $1500 and the truck $1200", "the binoculars don't seem very controlled currently, only hard left, right, up, or down. and they should be more zoomed in", that the women's shirts, with two dots on the chest, read as suggestive, and that a log's length should show before lifting it.

- **The saw shed's yard.** Its cradle, 15 cells, and the beam rack's top row were building cells from the purchase, solid, with nothing drawn on them until the shed stood: an invisible wall. Now only the shed and the rack's bottom row, where its trestles stand, are solid (`shed::solid_cells`); the cradle and the row above the rack are dirt, walked over as any log lying on the ground is. Nothing is put down in a bought shed's cradle but the giant the jinker lays in (`shed::on_cradle`, in `haul::put_blocker`). The skids and the rack are drawn from the purchase, so the site shows the yard it keeps.
- **When it stands.** The shed, like the barn, stands the morning after it is begun, slept or not; nothing said so but the shop's line. Now a line in the tips' band says it when either is begun, bought on a clear lot or its roped lot cleared ("The shed stands by tomorrow morning", `tips::Note::Site`); on foot within a cell of the site the hint bar reads "shed stands by morning" or "barn stands by morning" (`shed::near_site`, `barn::near_site`); and the jinker loaded near the bay of a shed not standing says so in place of lining up.
- **Prices.** The chainsaw $1,500 (from $1,200) and the truck $1,200 (from $1,000): the truck still comes between the bow saw and the chainsaw (D14).
- **The binoculars.** Up, the view starts `glass_lead`, 64 pixels, ahead the way faced, and the arrows pan it `glass_pan`, 2.5 pixels a step, any way, diagonals at the same speed, as far as `glass_reach`, 220 across and 140 up or down; the logger turns to face the view's longer way. The lenses show the world `glass_zoom`, 2, times nearer: the engine has no camera zoom, so the frame drawn is magnified by its ring displacement (rule 34) about the middle of the two lenses, a radius of 128 at an amplitude of 64, its most; inside it each pixel reads from half its distance, and the rim past it is pressed a little, as a lens's edge is. What counts as in view is the part the lenses show (`glass::sight`).
- **A log's length.** At the designer's "when i go to pick up a log under or equal to 4M (z) shows. can we also show the length of the log?": facing a log on the ground, the hint bar's lift, load-sled and too-heavy hints carry its length, "hold Z lift 3 m", "hold Z load sled 11 m", "11 m too heavy to lift", so it is never guessed or found by opening cut mode.
- **The townsfolk's shirts.** Each body's two fold pixels across the chest (`TTVTTVTT`) are a collar at the neck and a hem at the waist on every one of the seven, front and back, in `scripts/make_folk.py`.

Turned down: the cradle solid only while a giant lies in it, which would change the map under whoever stands there; magnifying each lens about its own middle, which shows two different places; and a zoom drawn by scaling every sprite, a second way of drawing the world.


## D103. The winter start: a day of it, tufts through the snow, and the west road open

At the designer's playtest of 2026-12-13, looking at the yard under snow: "a little to much white for winter (realistic i know, but hurts eyes a bit). what if we just added small (but like "2ft" tall) patches of winter flowers or grass (alive or dead) or something just sparsely around", "lets also make a new game start with only that day left for winter. so once you go to sleep, it is spring", and "a new game, we should not ahve the 3-4 trees "blocking" the road going into town".

- **Tufts through the snow.** In winter, one cell of grass in `[seasons] tuft_one_in`, 9, with grass on all four sides, shows a patch of one to three knee-high tufts, from a hash of the cell (`seasons::tufts`): dead grass, a sprig of winterberries, a low juniper dusted with snow or dry seed heads (`winter_tuft` in `assets/winter.sprites`), the patch mostly of one look. They are drawn flat after the graded ground, in their own colors, under the shadows, at home and in town, and block nothing. Hand-shaded with no outline: the engine's outline made each a dark blob on the snow.
- **A day of winter.** `[seasons] start_day`, 7, is the day of winter a new game's first day is: the season and the day in it come from `seasons::year_day`, the day's count shifted by it. The first sleep wakes on Spring 1; winter comes again on day 23. A save keeps only the day, so a save made before this one reads its days shifted: its Winter 3 is Spring 2. The starts in a season (`scenarios::in_season`) take its next first day, `seasons::first_day_of`.
- **The west road open.** At a new game, and on loading any save, the map's pines in a box at the road's west end, from a row above it to four below it and 14 cells east, are taken off the map as if felled with their stumps gone (`town::clear_west_road`, `ROAD_CLEAR`): the two standing on the gravel and the five whose crowns stood over it. The map file keeps them, so every other tree's id holds and a save's felled list reads as before.

Turned down: snow thinned or greyed, which the designer called realistic; tufts sorted among the figures, which at their height only adds work; the pines deleted from `homestead.map`, which renumbers every later tree and breaks every save.

## D104. The truck driven by hand in town, and whose home it is in the hint bar

**Decided** (2026-12-13) by the designer, passing on a suggestion: "someone suggested keeping the truck on the road in town, but you can still "drive" it forward and backward (some intuitive way to turn around maybe?) so you don't have to see a menu in town. also, when you walk up to someones house, maybe show the name of owner in the bottom bar". Asked, the designer took each of the agent's recommendations: the truck faces the way pressed and U-turns on the spot; `a` at the cab gets in and at the bed opens the Bed tab; the names shown on foot and at the wheel. This takes back D59's "on rails" for the drive alone, and D59's turned-down "the truck steered by hand in town": it is steered, but only along the street and the lane, so the reasons D59 gave (the townsfolk, the paving, the asks' marks) still hold.

- **On the road, by hand.** At the wheel in town there is no menu. The truck keeps to the street's lower row and the lane's line (D88). Left and right drive it along the street; down, within `errand::LANE_REACH` (12 px) of the lane's head, rolls it to the lane's line and down the lane, to no further than the church's stop; up, or left or right, on the lane drives it up to the street, where left or right turns it onto the street. It drives at its speed, 2 px a step, stopping short of anyone in its way and waiting, as before.
- **Turning round.** Pressed the way opposite to the one it faces, it stops and turns round where it stands, in `[truck] town_turn_steps`, 30 steps: drawn from the side it faced, then from the front (or from the side, on the lane), then the other side, a third each (`errand::shown`). The hint bar says "turning round". It turns only where it and its trailer, straight behind it the other way, fit with no one in them; the trailer is then behind it at once.
- **Parked with `b`.** `b` gets out where it stands, beside the cab, on the side of its stop's place, or the other. Within `errand::STOP_REACH` (10 px) of a stop's spot along its row or line, the nearest, it is parked at that stop (`Event::Parked`), and everything D59 does at a stop works as it did: the Bed tab handing an ask over, a project's lot taking its parts, the general store buying off the bed. Elsewhere it is parked at no stop.
- **Home off the east end.** Driven right off the street's east end, `TRUCK_IN`, it goes home by the trip's fade, as Home did. The hint bar says "> home" near it.
- **Cab and bed.** On foot, `a` at the parked truck gets in when the logger faces its cab, the front half of its footprint, and opens the Bed tab when they face its bed, the back half, or its trailer, the one they face more of (`errand::part_at_hand`); the hint bar says "Z drive" or "Z bed". With full hands, `a` at either loads the bed, as before. The truck's menu has the Bed tab alone; the Drive tab, its stops and Home, are gone.
- **Whose home.** The hint bar names the place before the logger: on foot, standing in the two rows before a home's door, who lives there ("Mabel & Otto's", "June's"; "Nell's" and "Teo's" down the lane once they have moved in, nothing before), or "The stage" and "The church" in the zone before their lots once they stand; at the wheel, the stop the truck stands at, by who lives there or by its name ("Farm", "The square"). A shopfront's door hint already names it.

Turned down: backing up slowly with the opposite arrow and turning only at a few spots, and a tap to back up with a hold to turn; getting in with an empty bed and a "Drive" row on the Bed tab otherwise; the names on foot only.

## D105. Goods turned to face the logger, seats sat on every way, and loads taken off the truck by hand

**Decided** (2026-12-13) by the designer, from a player's feedback ("Be able to rotate placeable items (planters, benches, picnic tables)", "Sit more than one direction on benches and picnic tables", "Be able to take stuff out of the truck with player character (Would especially help with fences and lampposts)"), picking the agent's recommended answer to each of four questions. Built on the branch `turning-decor`, in the sibling worktree `../clanker-logger-turning`, since another session was building seasons (D96) in the main folder at the same time.

- **Turning.** A good with a front, the bench, the chair, the table, the planter, the picnic table, the signpost and the mailbox, is set down facing the logger: its front toward where they stand, so the way it faces is picked by the side it is set down from, with no new key and the same on a pad. Facing left or right it takes its cells across and down swapped, a bench two cells down and a picnic table two across by three down, and is drawn from the side (`_side` sprites, mirrored to face left); facing up it is drawn from behind (`bench_up`, `chair_up`, the mailbox mirrored), the rest the same from either side. The rest, the stool, the birdhouse, the fence posts, the lamp post and the garden's goods (D90), have no front and always face down. `Decor::facing` is kept in a save; a decoration saved before faces down. Fence posts one above another are joined by rails too (`fence_rail_down`).
- **Sitting.** A bench or a chair is sat on facing its front, whichever way it was turned, the logger drawn behind it when it is seen from behind. A picnic table is sat on from the side the logger stands on, on that side's bench, facing across it: facing down behind the table from above, facing up in front of it from below, and facing in from either end when it is turned. On a stool the logger turns round and faces back the way they came, as they sat before facing down from below. `decor::seats` lists each good's places to sit with the way each faces; `sit` takes the nearest. New logger frames: 19, sitting seen from behind, and 20, from the side, mirrored to face left.
- **Taking off the truck.** At home, with empty hands, `a` held at the truck or its small trailer takes its last load off into the arms, as a piece or a decoration is lifted (D23, D70): the last armful of goods but an oak beam, else the last piece light enough to lift; with only what is too heavy left, it is refused. A tap still gets in, once let go; with nothing on the bed it gets in at once, as before. The hint bar says "hold Z take off". In town the Bed tab (D59) stays the way.
- **Checked.** `tests/decor.rs`: a bench set down from the side turned and drawn from the side, picked up and set down again from below facing down; the goods without a front always down; `yard_turned`, a new start with every turned good, each on its cells and drawn with its sprite and flip, the mirrored ones on their own cells, rails down a fence; a bench or a chair sat on facing its front, from behind drawn under its back; a picnic table from either side, turned or not; a stool facing back the way the logger came; a turned yard in a save and an older decoration facing down. `tests/truck.rs`: a tap gets in, held the goods come off first, then the last light piece, an 11 m piece refused and kept, an empty bed boarded at once. `tests/truck_trailer.rs`: held at the trailer, the last load comes off. Looked at in shots of every seat; not played in a window.

Turned down: a key to turn the ghost (Shift has no pad button yet, D84, and a tap of `a` already does a lot), always sitting the way the logger faced, even on a bench's back, and `b` at the truck to take a load off, since `b` puts down everywhere else.


## D106. The world's small sounds: footfalls, hooves, the engine and the wind

**Decided** (2026-12-14) by the designer, from a player's idea ("add more ambient noises. like footsteps for the player/animals. some engine humming for the tractor and truck. wind sound too."), at their "Decide it and build it here" on the agent's proposal.

- **One-shot sounds on a beat.** The engine plays a sound once for an event and holds none, so nothing loops: each is a short, quiet sound played over and over on a beat, `vary` making each play a little other, so the beat reads as walking, an engine running or the wind, not as a click repeated. Nothing is kept; each beat is read off the walk, an animal's age or the clock's steps (`ambient::step`).
- **Footfalls.** A foot comes down as the walk's frames put one down: the first step and every second frame after (`[player] walk_frame_steps` × 2, 16 steps, about four a second, half that carrying a heavy load since the walk's frames run on), at home and in town, on foot only. Its sound is by the kind under the foot (`Ground`): grass and dirt a soft pat, under winter's snow a squeak and crunch, gravel, ballast and a gravel path a crunch, paving and the stone and brick paths a heel's click, the bridge, the jetty and the rails a knock of planks, and the ford a splash. They are the logger's own, heard in the middle.
- **Hooves.** The big animals, the deer, the fawn, the stag, the moose and the bear, are heard as they walk (every `[ambient] walk_stride` steps) and bolt (every `flee_stride`), from where they are, quieter the farther (D38), and only within `hoof_reach` of the view. The small ones, the rabbit, the fox, the birds and the rest, make none: they would be a patter of clicks under everything.
- **The engine.** At the wheel of the truck a chug of its petrol engine every `[ambient] idle_steps` standing and every `moving_steps` while an arrow drives it; the tractor's diesel and the riding mower's are lower and knockier, on the same beat. Each chug runs into the next, so on the beat it is a hum.
- **The wind.** On a breezy day (D71) a gust is heard as each front runs by, by `wind::gust_at` at one place, about one every 7 s with one in three skipped as the woods' gusts are: air swelling through the trees for about a second and dying away, at home and in town. A calm day has none.
- **Quiet.** Each is well under what the logger does, so they sit under what happens and never cover a refusal or a call. First built a footfall about 14 dB under a chop, the engine and the hooves about 10 dB under it and a gust about 6 dB under; played after v0.16.1, the designer found them "over stimulating" ("all new sounds we have need to be lower volumes and maybe tweaked for walking"), since what counts is a second of them, not one: a few deer bolting gave ten hooves a second, as loud as a second of chopping, and footfalls and the truck's chug were within 11 and 7 dB of it. Now a footfall is 29 to 32 dB under a chop (the grass's the quietest, the walk's most common, and duller; first lowered 10 dB, and at the designer's "steps are still to loud, other sounds seem better" 8 dB more); and at their "still to loud at least in winter for walking", the bright footfalls set by ear, not by the meter: snow, gravel and paving had their weight at 2 to 3 kHz, where the ear hears some 10 dB more than at the grass's 180 Hz, so at one energy they were heard far louder, and a new game starts in winter, whose snow is under every step off the road. Snow's crunch is lower and more muffled now (its weight under 500 Hz, from 2.2 kHz), and snow, gravel, paving and the ford are 6 to 10 dB under the grass's pat, the planks 2 dB; then, at their "up it by like 10% and cut deer walking by like 30%", every footfall 1.4 dB up, a tenth louder as the ear hears it (the engine's 10 log2 of a level), and the hooves 5 dB down, three tenths quieter, and at their "cut the dear by another 15%" 2.3 dB more and "cut the deer by like 30% more" 5.1 dB more, -66.4 dB, the engine 18 to 19 dB, a hoof 36 dB and a gust 16 dB under; a big animal's hooves come every 30 steps walking and 15 bolting (from 20 and 9), and only from the view (`hoof_reach` 0, from 48). A second of walking is some 28 dB under a second of chopping, of driving some 17 dB under, and `tests/ambient.rs` holds a second of each, not only one play, under it.
- **Checked.** `tests/ambient.rs`: a footfall each beat of the walk on grass and none standing; gravel on the west road, water in the ford and snow in winter; the engine at the wheel faster driven, the tractor's its own, none on foot and no footfalls at the wheel; a deer's hooves at its place and a rabbit's none; gusts on a breezy day and none on a calm one; and each sound short and under the chop. `tests/sound.rs` counts them among every event's sounds. The tests that check one action's events leave them out with the animals' calls (`common::no_calls`).

Turned down: a looped hum or wind, which the engine does not play (a sound is at most 10 s and played once); a footfall for every animal, which on the wider map would be a patter under everything; and the wind's sound following each tree's gust, which would be many at once on a screen of woods.


## D107. Playtest fixes of v0.15: the binoculars at the map's edge, asks left at the door, and the truck's U-turn at the street's end

At a player's three reports of v0.15 (2026-12-14), given to the agent by the designer: "binoculars wont go anywhere near the edge of a map. sometimes seem to get stuck and dont actually look far away", "cannot drop anything off at hanks, nor at the spot he sits by the pond. i'm not sure if i am in the wrong area or if its just broken" and "if you drive to the very west side of town, you can not turn the truck around".

- **The binoculars at the edge.** The view swung by the pan as far as `glass_reach`, but the camera stops at the map's edge (and the homestead is in the map's top-left corner), so a pan toward the edge ran on out of sight and had to be panned back as far before anything moved: stuck. Now where the camera stops, the lenses look on off the screen's middle toward the edge, the magnification's ring moved with them (`glass::look`, by at most `LOOK_SHIFT`, 100 across and 56 up or down, so it stays over the lenses), and the pan is held to where the lenses can look (`glass::within`), so each step of it moves what they show either way. What counts as in view through them moves with them (`glass::sight`). And they look farther: `glass_reach` is 420 across and 260 up or down (from 220 and 140), at `glass_pan` 3.5 pixels a step (from 2.5).
- **Asks left at the door.** An ask's goods were taken only by the one who asked, in person, though Hank's notes said "Leave them by my door" and he is out most of the day (at his pond spot only until mid-morning, then at the well, the garage and home, inside); the truck's bed already unloads at the asker's door whether they are in or out (D59). Now on foot too: before the door of the home of the one who asked (`town::home_front`, as the hint bar names it, D104), facing it, with what their ask taken wants in the arms, the hint bar reads "Z leave by door" and `a` leaves it there (`folk::Listener::Door`), counted and paid as a part handed over, the talk box saying what was left ("By the door": "Left for Hank: that's 1 of 4.", and the last of it paid). Met about town, they still take it from the hands.
- **The U-turn at the street's end.** A U-turn needs room for the truck and, with its trailer, the trailer straight behind it the other way; at the street's west end, the map's edge, that is past the edge, so pressed the other way it never turned. Now a U-turn pulls forward the way it turns to, over its steps, as little as gives the trailer room, up to `MOST_PULL`, 48 pixels (`errand::turn_room`, `Turn::pull`, kept in a save with a default of none), on the street or between the lane's ends; without the trailer it turns on the spot as before.
- **Short logs on the truck.** At the designer's "looks like the truck with small logs looks off": seen from the side, each piece on the bed lay on a row of its own, pushed to the cab's end, so short logs stood in a tall, ragged stair over the cab. Now each goes on the lowest row with room for it, end to end after those there (`truck::packed`), on the truck's bed and its trailer's; logs of 2 m and more on a 4 m bed still take a row each.
- **Checked.** `tests/glass.rs`: at the map's corner the lenses look off their middle toward it and see within a few cells of the edge, a step back moves them at once, and the ring is about where they look; the pan held where the view stops. `tests/quests.rs`: Hank's jetty logs left at his door while he is out, the wrong length or facing away taking nothing, the last paying, every line in the box. `tests/errand.rs`: at the street's west end, with the trailer and without, the truck turns round and drives east, the trailer on the street. `tests/truck.rs`: short logs packed end to end in rows.

- **Revised (2026-12-15): the ring stays on the lenses, the view goes past the edge.** At the designer's screenshot, "looks like bionoculars are still messing up some. maybe just the right lens?": the ring can magnify only 128 pixels round its middle (the engine's most displacement, 64, over half of a zoom of 2), and moved 100 off the lenses' middle toward the edge, the far lens lay in its pressed rim, the world there unmagnified and squeezed. Now the ring is always about the lenses' middle (`glass::MIDDLE`, `LOOK_SHIFT` and `look` gone), and with them up the camera goes past the map's edge (`camera::follow_past`, `check`'s `past`) by `glass::past`: as far as the dark round the lenses hides, from how far their rims read from through the ring (`glass::seen`), so they see right up to the edge and never past it; the pan stops there (`within`). `tests/glass.rs`: at the map's corner the view past it by `past`, the lenses up to the edge and not past, the ring on `MIDDLE`, and back in the map let go. And at "yes, narrow the lenses too": their outer edges had lain 142 pixels from `MIDDLE`, past the ring's 128, a thin strip of each squeezed; now each lens is 80 across its radius (from 86), their middles 96 apart (from 112), every pixel of both inside the ring (`tests/glass.rs`).

Turned down: letting the camera show past the map's edge for the binoculars (the world has nothing drawn there; revised above, since only the dark round the lenses covers it); a drop zone at each home with its own outline (a door is where the truck already unloads, and the hint bar already names whose home it is); and refusing the U-turn with a sound (it can always be made by pulling forward).

## D108. Played by touch: the engine's controller with its Shift

At the designer's "tag and deploy all work. should have touch controls and mobile work" (2026-12-14). The engine plays a game on a phone's browser with a controller it draws (its A152), and since its A156 gives that controller a Shift button above `A` for a game that sets `Game::TOUCH_SHIFT`, which this game did on the `touch-shift` branch, with its A157 moving the controller into the black bars beside the game on a phone held sideways. What was left was to say the game plays by touch: `Game::TOUCH` is `Touch::Controller`, so the web build writes `touch.json` as `controller` and the games page says "Plays by touch.".

- **Checked.** `tests/touch.rs`: `TOUCH` is `Controller`, with `TOUCH_SHIFT` and `KEYS`. The web build served on this machine in a browser at a phone's 844 by 390, with touches sent by script: the controller drawn at the first touch, a tap on `A` starting a new game, the d-pad walking the logger, and the hint bar naming `A` and `Start`. Not checked: a real phone.

Turned down: a Shift button drawn by the game itself, a tap of the left mouse button over it read through `Game::POINTER` (built first in this session, before the engine's A156 was found on `main`; the engine's button sits with the others, works on a pad as X, and needs no pointer or cursor in the game).

## D109. The train going by rumbles

**Decided** (2026-12-15) by the designer: "add a rumble sound for the train passing", after "up the train some", when the train's only sounds were the crossing's bell and the whistle when held.

- **A voice, not a beat.** D106 turned down a looped hum since the engine played none; its A113, since built and pinned, plays voices, sounds the game names from its state each frame and the engine loops for as long as they are named. So the train's rumble is one: `Game::voices` names `train_rumble` while a train is on the map (its bells done), and nothing of it is kept.
- **The sound.** Two seconds that go round, the end blended into the start (`loop`, `blend`): low noise for the roll and the cars' weight, a band of noise round 420 Hz so small speakers carry it, and the wheels' clack over the rails' joints, two pairs a go round. -36 dB a second at full level, ten under a second of chopping and well over the footfalls and the engines.
- **Where and how loud.** It is heard from the point of the train nearest the ear (`rail::rumble`), so a long train passing close is close all along it, and the engine's rule of a place makes it fainter with distance and pans it, silent past `HEARING`. Its level and pitch go with its speed: at full speed its whole level and pitch, slowing it lower and quieter, and standing, held short of something on the track or at the station, `RUMBLE_STILL`, 0.35 of it, at 0.85 of its pitch.
- **None** in town, asleep, on the trip, or under the map screen, where the world stands still.
- **Checked.** `tests/rail.rs`: no rumble before the train is on the map, one while it is, from a point of it, at full level at full speed, quieter and lower held short of the logger, and none under the map screen. `tests/sound.rs`: the voices go round in 2 s, and are left out of the events' sounds and their 2 s limit. `cargo sim run --set start=train_due --mix` hears it rise from nothing to full and fall away.

Turned down: the rumble as a chug on a beat, as the vehicles' engines are (a train's roll is steady, and a beat of many cars' wheels would be a rattle); and one voice for each car (one at the nearest point is the same in the ear and far simpler).

## D110. Shift lifts the mower's blades

**Decided** (2026-12-15) by the designer: "can you add shift to the mower to stop cutting while it is held".

- **Held, not toggled.** While Shift is held, pushing the push mower or driving the riding mower goes on as before, at the same pace and the same way, and mows nothing (`mower::blades_up`); let go, it mows again. So the logger can cross grass to where they mean to mow, or turn at a row's end, without cutting a stripe. Nothing is kept, and no sound marks it.
- **The hint bar** names it while mowing, "Shift lift", and while it is held says "blades up" in place of "mowing".
- **Checked.** `tests/mowers.rs`: each mower held with Shift moves as before and mows no cell, the bar says "blades up", and let go it mows again.

Turned down: a toggle on a fresh Shift (a held key is what Shift does elsewhere, the planter's row and the tractor's rear, and a toggle forgotten leaves the grass uncut with no sign).

## D111. The truck's engine is a steady purr

**Decided** (2026-12-16) by the designer: "can we change the truck sound? sounds like a steam engine and too loud. the start up sound is great".

- **A voice, not chugs.** The truck's engine at the wheel was `truck_hum`, a chug of band noise played every 24 steps standing and 12 driven (D106); a chug on a beat that slow is what a steam engine sounds like. It is now `truck_engine`, a voice (the engine's A113, as the train's rumble, D109), named while the logger drives the truck, at home or in town: a steady purr of a petrol six, its firing at 35 Hz in grains with its harmonics over it and a little air, two seconds that go round. None asleep, on the trip or under the map screen.
- **Opened up driven.** `Truck::rev` counts up a step while an arrow is held, to `truck::REV_STEPS` (half a second), and back down while none is, or while a menu or the map screen has the arrows: the voice goes from `ENGINE_IDLE`, 0.6 of its level, at its own pitch, to its full level a third higher. Kept in a save, defaulting to idle.
- **Quieter.** At full level it is -50 dB a second, some 7 dB under the old chugs driven, and under the tractor's.
- **The start is kept**, `truck_start` as it was, the voice coming in under it at its idle.
- The tractor's and the riding mower's chugs are left as they were (D106).
- **Checked.** `tests/ambient.rs`: no chugs at the truck's wheel, the voice idling, opened up and higher driven, falling back let go, none under the map screen or on foot; and a second of it under chopping and under the tractor's. `tests/sound.rs`: it goes round in two seconds.

Turned down: shorter, softer chugs on a faster beat (overlapping chugs still pulse, and a beat fast enough to fuse is a sound played sixty times a second).

## D112. An art and animation pass

**Built** (2026-12-23) at the designer's "Can you do a pass on art and animations for this? ... just choose whatever you want and continue working", on branch `art-pass`. Every choice below is the agent's, for the designer to judge. Nothing the rules read has changed: no timing, price, collision, save or `Rng` draw.

- **Three colors freed and spent.** Denim's ramp was a near copy of water's (`#26375e` by `#1e3658`, `#3c5a91` by `#2f5e86`, `#5f82bd` by `#5289b0`), so denim now takes water's keys and three are free in a palette that stays at 32: `S` snow_shade, between stone_light and cream, so snow has a shade of its own and a shadow on it is soft blue and not grey; `G` grass_bright, a light over grass_light for spring and for a leaf in the sun; and `O` rust, for fall's leaves.
- **Ground.** Grass, dirt, gravel and water were each split half and half between two keys, which the engine's guide calls camouflage, winter's cream on grey the harshest. Each is now one main tone with patches (`tones`, `warp`, `even`): grass light in places and dark in others, a yard of one brown with worn patches, a road of dirt with stones in it, water in long streaks with a light far bank. In winter the main tone is snow in shade with cream where the sun lies, which is less white than before (D103's "hurts eyes a bit"), and the dirt's worn patches hold the snow.
- **Trees.** Every silhouette is as it was, so what hides the logger is too. `scripts/make_trees.py` paints what is inside: a pine in tiers of boughs, a maple in clumps of leaves (`scripts/leaves.py`), each lit from the top left. Winter's maples are bare, limbs and twigs with snow along them, in place of D96's brown stand-in; the pines carry snow on their boughs; fall's maples are red, orange and gold. The giant oaks and the square's old tree have their seasons too, where they kept their summer leaves in the snow: bare in winter but for an oak's last dead leaves, fresh in spring, russet in fall.
- **Snow on the roofs.** Every building, and the well, the board, the signs and the like, has a sprite of it under snow, and what flowers one that stands dry (`assets/snow.sprites`, `scripts/make_snow.py`), which `seasons::dressed_sprite` gives in winter.
- **A felled tree comes down.** Its trunk still lies on its cells from the step it is felled (D17), so nothing a rule reads has moved, but it is not drawn until the tree has landed: the tree stands cracking for 28 steps, a pixel's jolt a crack, then goes over in 34 more, slow and then fast, to land on the crash its sound has always had, 62 steps in. To a side it turns about its foot; up and down the screen it is drawn out from the height it stood to the length it lies. Cutting or taking the trunk sooner ends the fall at once, so quick hands are never held up.
- **What flies and what is left.** Chips and sawdust from a cut, needles, leaves or snow shaken out of the crown, dust under what lands, clods from a planted cell, splashes at a cast, exhaust, the logger's breath in winter; footprints and wheel tracks in snow, in dirt and in fall's wet grass, a shade darker by the palette's ramps, filling in after 9 s, or 25 s in snow. All of it is `src/fx.rs`: fed by events, rolled by hash and not the world's `Rng`, bounded, in no save, and a test plays the world with and without it to the same end.
- **The logger at work.** The axe floated beside a logger who stood as if idle. Now they have a body through the stroke (`logger_work`, `scripts/make_work.py`): raise, hang, swing with a blur, strike bent over with the eyes shut, and work it loose, every tool with their hands on it. The strike is on the step it was.
- **People, animals and machines.** Arms swing against the legs in the walk of the logger and the townsfolk, and everyone blinks. The deer and its like walk on four beats, near legs then far, flick their ears and tail, and bound when they flee; the fox, the raccoon and the bear walk so too; rabbits, squirrels and birds leave the ground when they hop. The cow is redrawn, and standing it swishes its tail, flicks an ear and puts its head down. The truck and the tractor have planks, windows, louvres and lights, and the logger is seen at the wheel.
- **Small life.** `src/nature.rs`: daisies, bluebells and buttercups in spring, poppies, clover and seed grass in summer, dry grass, mushrooms, asters and leaves in fall, in drifts, leaning as a gust passes and away from the logger's boots, and none where the grass is mown; reeds along the banks, lily pads on the ponds, ice along winter's edges; butterflies on a dry spring or summer day, fireflies on a summer's night, leaves coming down off fall's maples, and smoke from the homes' and the cabin's chimneys. Each is worked out from its place and the clock, so nothing is kept, saved or stepped.
- **A giant's bark** runs in furrows along the log, where it was a pattern of dots, on the ground (`make_giant.py`) and on the jinker (`cow::draw_wide_log`).
- **Cut wood is pale.** A log's ends and a stump's top were two browns off its bark, so a woodpile was a dark comb; they are now the color of fresh wood, the bark lit along its top.
- **Roofs.** `scripts/make_roofs.py` lays each roof's courses seam to seam, one shingle here and there bleached or mossy, with the wall's first row in the shade of the eaves; it works in place and a second run changes nothing. `make_stage.py` and `make_snow.py` go after it.
- **Townsfolk.** Whoever the talk box is open with nods along; Hank's boat rides the pond by a pixel; everyone out of doors, the cow and the big animals breathe in winter (`nature::breaths`).
- **Lit windows.** While the lamps are lit, the panes of a home with someone in, the warehouse and the finished cabin turn yellow (`clock::draw_panes`), a shadow passing now and then; the cabin gets the same light at its windows as the others.
- **The church and the stage.** D88 calls the church white and it was drawn in brown boards: it is white clapboard now under slate, with colored glass, a stone footing and a paneled door; the stage has red curtains tied back at its posts.
- **Frost and the woodpile.** In winter `nature::frost` leaves ruts, an iced puddle or crumbs of snow on bare dirt and drifts on the square, and `nature::ruts` two wheel tracks along the road, which the snow had hidden; the woodpile's stacks are drawn longest at the bottom (the drawing alone: `stock` keeps its order).
- **Smoke and fire.** A puff is two lobes in three tones, all the train's bodies drawn before their lit sides, so the plume is a cloud and not a string of discs, and it breaks up into holes with age, in a layer dissolved in five steps; a burning kiln has a fire in its door, four looks.
- **Faces.** The talk box has the speaker's face on its corner (`scripts/make_faces.py`, 36 by 36, three frames), in the skin, hair and clothes of their figure; a sign or someone not at the door has none. The text keeps its place and width.
- **Blossom.** Spring's maples in the light tone blossom in the skin ramp's peach and cream (`trees::in_blossom`), so spring's far bank has its own look as fall's has; `litter`'s petals lie under them, and the map shows them.
- **Lamps on snow.** Winter's lamps are drawn warmer than the tuning's colors (`SNOW_LIGHT` in `clock.rs`): the snow throws back all three channels, and a lantern on it was a white hole. And every lamp shows less the lighter it is (`lamp_strength`), whole at night and out by morning, since at dawn a lantern was a glare.
- **The stoop.** Planting, lifting and setting down bend the logger's knees (`fx.stoop`, the six frames from `player::STOOP_FRAMES`). Nothing waits for it: a step in any direction ends it.
- **Wild geese.** A V of five to eight now and then by day, south in fall and north in spring, over everything, with their shadows to one side (`nature::skeins`); a look alone, in no book.
- **The map.** Its grass and trees take the season's colors, a leafy tree its own, and the top of each clump is lit (`overview::crowns`); `runs` and the places are as they were.
- **A cast.** The rod goes back and throws, the bobber flies out for 18 steps, the line sags once it lies on the water and goes straight, the rod bent, at a bite, and rings spread from the bobber (`fishing::draw`); the line is out from the press, as before, so a bite and a strike keep their times.
- **A picture of what is picked.** A board hangs under the menu's right end with the item, or the good, picked standing on grass (`menu::SAMPLE`); a building, or room in one, has none. No row moved.
- **The bridge and the line.** A deck's cells, bridge and jetty, draw two planks each with a beam along its sides (`nature::planks`), where they were a brown patch with rounded corners; the ballast is gravel (`noise 2`) where it read as paving, and the gravel road is dirt with stones in it where it was a checker of two greys and a brown. The kinds are as they were.
- **Turns.** The rules still turn the truck and the tractor a quarter round in one step. For four steps after, or eight for a half round, they are drawn from the corner between (`src/turns.rs`), a sprite of small models drawn by `scripts/make_turns.py`, with the bed's logs and whatever is on the tractor's ends as plain shapes, too short a look for more. The truck's small trailer is drawn so as long as it is pulled at a slant. The church's windows and the nursery's glass light up after dusk as the homes' do.
- **The townsfolk's hands.** At their spots they have something to do (`folk::prop`, `assets/props.sprites`): whoever sits on a bench their own pastime, Hank a rod at the pond, down a hole in the ice in winter, a basket at the shops and stalls, a pail at the well. Drawn over them by the time, and gone while they walk.
- **Rain.** A puddle is now a sprite, one to a block of cells at most, on bare ground and roads and small ones in the grass, with drops' rings running out over it. A foot or a wheel in one splashes and leaves no mark. The townsfolk put up umbrellas, each their own color.
- **The bare yards.** Pebbles, chips, bark, ruts and weeds, one to a block of cells at most, till winter's frost takes their place (`nature::scrap`).
- **Sleep.** Stars come out over the dark of its fade and the moon crosses them, gone with the first light (`clock::draw_sky`). The fade is as long as it was.
- **Clouds.** On a clear day their shadows cross the land from the east, a shade darker over all that stands there (`nature::clouds`, `assets/clouds.sprites` by `scripts/make_clouds.py`), a pixel every nine steps.
- **Pay.** Money come in slides a card with its sum up from behind the menu, or over the logger's head, with a few coins (`fx::draw_pay`, `draw_coins`); one pay soon after another adds to it.
- **A first find.** An animal new to the book slides in a card with its picture and name (`book::draw_find`), one after another when several come at once; the line above the hint bar still says where the book is.
- **The turn of a season.** For the first eight seconds of a season's first morning petals, seeds' down, leaves or a flurry blow across from the east (`seasons::draw_turn`).
- **The map.** Its woods are little trees on a loose grid (`overview::woods`), one wherever the cells round it are mostly trees and nothing but, so the picture still follows the cells; `map_house` over the marks of what stands; names edged in ink, with no band behind.
- **Morning mist and moonlight.** Wisps on the water from dawn into the morning's first 45 seconds, thin white the water shows through, thinner as they go, and sparks on it on a clear night, over the night's dark (`nature::mist`, `nature::moonlight`).
- **Marks on the ground.** `marks.rs` draws every zone and every ghost, in place of a plain outline each: four corners and dashes, dim until the logger stands there and then bright and moving; a ghost's have dark between, for the snow, and a fall's run its way.
- **Pictures in the menus.** `icons.sprites`, 9 by 9, one at the head of each row (`icons::icon`), a band behind the row picked and a bar under the open tab, so a menu is read at a glance. Not one word or column moved but the `>`.
- **The weathervane.** The barn wears one, into the wind and swinging as the gusts that bend the trees pass it (`barn::vane`).
- **At ease.** Fifteen seconds idle, facing down with empty hands, the logger stretches, and as long after wipes their brow, in turn (`player::ease`).
- **Moths.** Up to three round each lit lamp on a dry night but winter's.
- **What it costs.** Release, medians of 100 frames each from 13 starts, before and after one after the other on one machine: draw and raster 3.1 ms before and 3.1 ms after on average, the step under 0.1 ms in both. Not measured on a phone.

## D113. Music: a short tune now and then, and quiet between

**Built** (2026-12-24) at the designer's "Draft ending and add music", on branch `music`. It answers Open question 7, and D30's turning music down, which stood while the engine played only one-shot sounds. Every choice below is the agent's, for the designer to hear and judge.

- **Six tunes.** One for each season's days, one from dusk to morning, and one for the town by day (`music::wanted`), about a minute each. They are a family: spring's tune, mi re do sol la do on a fingerpicked guitar, is winter's played slowly on a felt piano, with bells of ice, and fall's in a minor key as a waltz; summer is a lazy guitar and bass, the night a thumb piano over held strings, and the town a small waltz for an accordion. A new game begins on winter's last day, so the first sleep brings the same tune thawed.
- **More quiet than music.** A tune plays once through and is followed by two minutes of quiet (`[music] rest`), so about a third of a day has music. It never goes round: D106 was found "over stimulating", and a tune heard forty times a day would be worse than none.
- **It moves with the logger.** The town's tune begins as they come into town, dusk's and home's after 20 seconds. A tune cut short fades over three seconds, and by the dark of a sleep. It plays on under the map screen, and stops with the game under Esc.
- **In the ending** (D115) a tune playing fades as the logger takes their place and the church's bell begins, and two seconds after the first word the town's waltz begins and plays through the words, what was built and the credits, as long as the player takes over them, from its start again if it ends, and on into the yard. The credits do not name the music: nobody else made it, and "by Matthew Holmes" covers the game.
- **Quiet.** `[music] level`, 0.045, puts a tune at about -44 dB a second, measured in `sim run --mix`: 18 dB under a second of chopping, about the tractor driven, and over the truck's engine, the gusts and the footfalls. First set at 0.07, 4 dB louder, it stood well over every small sound D106 had turned down. Every tune's file is as loud as the others, so one number moves them all.
- **Turned down on its own**, in the Esc menu and nowhere else (2026-12-24, merged on 2026-12-25 at the designer's "Merge into both"), at their "make sure someone can control that sound only from the menu maybe". The game lists its tunes in `World::MUSIC`, and the engine's menu (its A208) has a row `Music` under `Sound`: a tenth at a time, Enter for off and on, kept in the engine's `settings.json` for every slot, not in the save. A change is heard once the menu closes, as `Sound`'s is, since the menu holds a game's voices. First built as `a` on the map screen, on, soft or off, kept in the save, and in v0.22 so; that was taken out, so there is one place to look. A save of v0.22 has the setting and loads without it, so music turned down there is at full again until it is turned in the menu: a game cannot set the menu's volume.
- **Made, not recorded.** `scripts/make_music.py` writes the tunes from text, a note at a time, its guitar, piano, bars, reeds and bass each a sum of partials that die at their own rates. Nobody else's recording or tune is in them, so `CREDITS.txt` has nothing to add. To change a tune, edit its notes and run the script; to use a composer's, put a WAV file in its place and set its length in `music::LENGTHS`, which a test asks for.
- **Small.** The engine reads music as a WAV file, a whole one, and a minute at the usual quality is 5 MB. These are one channel of 8-bit samples at 16,000 a second, a megabyte a minute and half that in a zip, the hiss of the rounding moved out of the 3 to 4 kHz the ear hears best. The web zip grows by about 3 MB, from 4.6.
- **State.** `World::music` counts the steps since the tune began, so a replay and a restored run hear the same; nothing of it is saved, and a load begins its morning with the season's tune.
- **Checked.** `tests/music.rs`: each season, the night and the town has its own; each file's length and its silent end; once through and then quiet; a day's share; the fades at dusk, asleep and into town; and the list the menu turns, every tune and no other sound. The row itself is the engine's to test.

Turned down: the notes played one by one as voices, which would cost no download but falls out of time wherever a frame is late; tunes in `sounds.toml`, which stop at ten seconds; music all day long; and a tune under the title screen, where the engine holds a game's voices.

## D114. The church's morning waits for the logger

**Decided** (2026-12-24) by the designer: "Build the fix", to the first piece of the ending's draft (M16a, `ending-draft.md` on branch `ending-draft`). Built on branch `church-morning`. The rest of that draft, the scene, the credits and the town's page, stays *Proposed*. The lines and noon are the agent's first guesses.

- **What was wrong.** The vows (D88, M18d) were held on the one morning the church first stood, until 130 seconds in, and nothing said to come; two of the town's pines stood before the church's door in the same columns as Mabel and Otto and hid them.
- **It waits.** `Projects::vows` is the day the logger was there, none until then. While it is none and the church stands, every morning is a morning of the vows (`projects::vows_day`, `vows_wait`), until noon (`VOWS_UNTIL`, 300 s) and not 130 s, and the town goes about its day after. Talking to Mabel or Otto at the door is being there (`at_vows`, `keep_vows`): they say their line of it before anything else, an ask of theirs taken or not. The rest of that day is still theirs, and the next is an ordinary one.
- **It is told.** Mabel's thanks for the last part ends "Come by in the morning, dear."; each such morning a line above the hint bar says "The church stands: they wait for you" (`tips::Note::Vows`), after a load too; and an afternoon the logger has not been, Mabel and Otto say that there is another morning (`waiting_line`). Mabel remembers the vows only once the logger was at them.
- **It is seen.** Three pines at the yard's foot are gone from `town.map`, the two before the couple and one that hid June, and on the vows' mornings the rest stand clear of the ground right before the couple, Rosa in the middle (`church_spot`).
- **The week.** Before the market is back, the church's ordinary mornings are counted from the day of the vows, not from the day it stood.
- **In a save.** `Projects::vows`, with no version bump: a save made before has none, so one with the church standing finds the town waiting on the morning it loads.
- **Checked.** `tests/church.rs`: two mornings missed and the third attended, the lines, the next morning ordinary, an old save, and no pine before anyone in the yard.

Turned down: the vows done as soon as the logger walks into the yard, which a truck driven past could set off; and the town waiting all day, which would empty the square until the logger came.

## D115. The ending: a place at the vows, what was built, and the credits

**Decided** (2026-12-24) by the designer, to "Should I build the closing scene and credits as drafted?" and its four defaults: "for credits, say something like made on clanker-engine by Matthew Holmes". The credits are their words; the rest is the draft's defaults (M16b, `ending-draft.md` on branch `ending-draft`), with the ten lines the agent's first guesses. Built on branch `closing-scene`. The town's page of that draft (M16c) stays *Proposed*.

- **The church morning is the ending.** It answers Open question 2 of `design.md`. On a morning the town waits (D114), until noon, `a` in the church's yard with nobody ahead, or to Mabel or Otto, takes the logger's place (`ending::offered`, "Z take your place"). This stands in for D114's talking to one of them as being there. The others in the yard are talked to as ever.
- **It plays** (`src/ending.rs`, `World::ending`): the picture fades to the logger in the open place among the town, facing the door; the bell's three strokes; ten boxes, Rosa's last; dark; a page of what was built, with the day, the buildings in the order they went up, the asks and the book; the credits; and the yard again. `a` is the next of it, and `b` skips from the words to the pages.
- **The clock holds.** The ending steps before all else in the world and nothing else of it steps but the townsfolk where they stand, so no order, animal or tree moves, and the day goes on from the same step. What moves by the clock (faces, water, the bell) goes by the steps it has played.
- **The view goes past the map's foot** by 56 pixels while the words are said, dark under it, so the talk box covers none of the yard.
- **Once a game.** `Projects::vows` is set as the yard comes back, skipped or not. The ending itself is not in a save, which is only made asleep.
- **The church waits for the market.** `posted` asks for Rosa's market day too, so the square is alive when the vows come. A church already taken, framed or standing is as it was.
- **After.** Rosa's "The town needs timber to grow again. Maybe you're the one." is "The town needed timber, child. It needed you more.", and the notice board with every building up and nothing left to ask says "Nothing to ask. Only thank you."
- **The asks counted** leave out the two for seeds that the nursery takes off the board undone, so the count can always be filled.
- **Checked.** `tests/ending.rs`: the whole of it with the clock at the same step, the skip, where and when it is offered, once a game and kept in a save, the pages fitting the screen, everyone in `CREDITS.txt` in the credits, and the board's thanks.

Turned down: a new building or a last great order as the end, more work after the town's story is told; and an end to play, as nothing in the game stops the logger (pillar 2).

## D116. Nineteen achievements

**Decided** (2026-12-24) by the designer, who picked them from a page of twenty: all but "Into stock", a log brought to the warehouse. The engine's achievements (its A206) are shown and kept by the engine and the launcher; the names, the words and what earns each are this game's (`src/achievements.rs`).

- **The list.** Timber!, Something back, Good company, Good neighbor; The far bank, A roof out there, Old fires, All aboard, Gentle giant; Market day, A town again, Friend to everyone; Quiet eyes, Naturalist, Angler, Four seasons; and hidden until earned, Forty years wed, Old Whiskers and First light.
- **They give nothing.** No money, no item, no line of talk. So the book stays what D101 made it, a reason to sit on the bench and not a task with a reward, and nothing in the game says how many are left.
- **From what a save keeps,** with no new field and no version bump. So a game played before this earns, as it is loaded, what it can still show, in one line. Two may be gone from an old game: a sapling planted shows only while one grows, and is earned at the next one planted; and the first tree shows by its stump or by wood that reached stock since the river (D47), else by the next one felled.
- **When.** Old fires as the kiln is lit, not at the charcoal by morning. A town again as the last project stands, not as it is framed. Four seasons on the 29th morning, the season the game began in come round. Forty years wed as the yard comes back after the credits, so nothing is said over the ending; skipped, it is earned too.
- **Friend to everyone** asks for every ask but Otto's oak and Hank's maple once the nursery stands, which takes the two off the board (`quests::closed`). Taken before it stood, they are still asked, and count. One way of playing shut it out, with two more: the giants all felled and their oak all sold, which D117 mends.
- **Otto's oak could not be handed over.** The truck looked for a log of the very length an ask says, and Otto asks for 3 m or longer, so once taken his ask stayed for good, a place of the three with it. `errand::wanted_by` now goes by the rule the asks are counted by (`quests::wants_piece`), and a game with it taken already can finish it. `tests/errand.rs`.
- **Checked.** `tests/achievements.rs`: each earned by its deed and by nothing before it, and kept in a save; the sets one short, whichever one that is; all nineteen in one game; and the first save of all.

Turned down: "Into stock", which comes a minute after Timber!; and one for money or for days played, which would make a chore of a game with no clock on it.

## D117. Oak that has run out can be grown again

**Decided** (2026-12-25) by the designer, at their "Build it" to the agent's proposal, which a review of D116 had found.

- **What is wrong.** Oak comes from the 24 giants and from acorns, and acorns are sold only once Otto has his twelve quarters or the nursery stands, which takes twelve too. A player who fells every giant and sells the oak before either can never have an acorn, so the nursery is never built, nor the church if the saw shed stands and its beams are sold: the town is never whole and the game has no ending.
- **The farm sells acorns also while no giant stands** (`shop::on_sale`, `giants::any_standing`), at their price and three a week as ever. The first giant grown takes them off again until it is felled, unless Otto has his oak or the nursery stands by then, which put them on sale for good.
- **A game stuck already is unstuck** as it is loaded: which giants stand is in every save, so there is no new field and no version bump.
- **Friend to everyone** (D116) can now always be earned.
- **Told** by the tips' band as the last giant falls, "New at FARM: Acorn", as anything newly on sale is. A game loaded with none standing is told nothing, and finds the row at the farm.
- **Checked.** `tests/regrow.rs`: none on sale with one giant left, on sale with none and after a load, three a week, one planted and grown and off sale, felled, told of and on sale again, and Otto's ask filled with quarters sawn from it.

## D118. The town's page on the map screen

**Decided** (2026-12-26) by the designer: "Build it", to "Should I build the Town page on its own branch?", the last piece of the ending's draft (M16c, `ending-draft.md` on branch `ending-draft`). Built on branch `town-page`. How it looks and its words are the agent's.

- **What was missing.** The game has an ending (D115) and said nothing of where it was going: the notice board tells of the next building alone.
- **A fourth page**, `Town`, on the map screen, from the first day: six plots, the stage, the two homes, the market, the nursery and the church, each drawn as it will stand (`src/town_page.rs`). One that does not stand yet is dark and says "Not yet"; one that does is lit and says the day it first stood, the market's its first market day. Framed is not standing yet.
- **The asks done** are in the corner, "Asks 14/20", counted as the ending's page counts them, without the two the nursery closed.
- **Nothing on it is picked.** All six fit at once, so up and down do nothing there.
- **Last in the row,** after Fish, so the pages players know are where they were, and it is one press left of the map.
- **The season's words are shorter.** Four names leave no room for "Winter, 5 days left", so the map says "Winter 2 of 7" (`seasons::of_label`).
- **In a save.** Nothing new: the days were kept already, so a game under way shows its own.
- **Checked.** `tests/town_page.rs`: all dark on the first day, each lit with its day as it stands, the market from its first day, the days kept in a save, everything inside the panel and off its neighbours up to day 9999, and the season beside the names.

Turned down: a list with a picture of the one picked, as the book has, which shows one building at a time and not the town filling up; and saying what each building needs, which the board and the lots' signs do.

## D119. Loading the truck from the driver's seat

**Decided in shape** (2026-12-29) by the designer, from players' feedback read with the engine's `cargo feedback`, at "you can work on any logger changes you think we should make / add"; the agent chose the rest, for the designer to judge in play. The player's words: "can we make the loading at the barn more obivous in a vehicle? maybe let you hit z while driving still to see the contents for loading". Built on branch `pasture`.

- **What was missing.** At the wheel of an empty truck in the drop zone `a` did nothing and the hint bar said only "X get out". The stock could be loaded onto the truck since D59, but only by getting out, going to the door and turning to the Stock tab, and nothing said so.
- **`a` opens the stock from the seat** (`truck::opens_stock`, `menu::open_at_wheel`) in the drop zone with nothing on the truck to unload, and the hint bar says "Z load truck". An oak beam, which never unloads (D87), does not count.
- **One tab, the stock**, of the wood and the shelf's goods. `a` puts a piece, or an armful, on the truck and the menu stays open; the line under the title counts, "Load truck 3/6", since the panel covers the truck. Any length goes on, as at the door (D75). `b` shuts it, the logger still at the wheel, and a second `b` gets out. The truck stands still while it is open.
- **The garden's goods and the saplings are not listed** from the seat: they never go on the truck (D90).
- **With nothing to load it opens all the same** and says so. A press that does nothing is what the player met.
- **A part load is not dumped by surprise.** Once the stock has been opened from the seat, `a` opens it again until the truck next moves or turns, or the logger gets out (`Truck::loading`), so it can be shut to look at the map and gone on with. After that `a` unloads as ever, which is also how a wrong pick is undone.
- **Nothing for the tractor.** Its trailer takes only logs, and on foot a log too heavy to lift already goes onto a trailer at the door (D75).
- **In a save.** Nothing new: the truck wakes in the yard.
- **Checked.** `tests/truck_seat.rs`, from the start `truck_at_wheel`: opening, the held press, the bed filled in one go with no piece lost, goods, the beam, the empty stock, `b`, the truck standing still, opened again and then unloading, the small trailer's twelve, and every row's picture and width.

Turned down: all five tabs from the seat, which would let the logger sleep and shop at the wheel; the menu opening by itself in the zone, which would stop a player only driving through; a second button to open the stock with a load on; listing what cannot go on the truck with a refusal; and the zone counting the whole of the truck and not its middle, which would change unloading too.

## D120. A gate for fences

**Decided in shape** (2026-12-29) by the designer, from players' feedback read with the engine's `cargo feedback`, at "you can work on any logger changes you think we should make / add"; the agent chose the rest, for the designer to judge in play. The player's words: "Gate for fences". Built on branch `pasture`.

- **What was missing.** A fence of posts (D70, D105) could close a yard off, and then the only way in was to lift a post out and put it back.
- **A good of the workshop**, "Gate", beside the fence posts on the Make tab, sold in town as the rest. Two pine of 2 m, 8 strokes, $120: the bench's wood, work and pay. *Proposed*.
- **Two cells long**, set down as a good with a front is (D105): across from above or below, running down from a side. The opening is 16 px and the widest thing that drives is 12 px across it, so everything fits: the truck and its small trailer, the tractor with any attachment, the log trailer and the jinker, both mowers, and the cow with her sled or planter. Set down from the other side it hangs on its other post, so two in a row can open away from each other. Rails join it to the posts in line with it.
- **A tap of `a` opens it and shuts it**, and `a` held lifts it as any good, open or shut. On foot one thing is chosen, the nearest in reach of the standing goods and the open gates (`decor::target`), so the tap that opened it shuts it and never goes to the post beside it, nor to the cow, a menu's zone or a sign there (`gate::ready`), as long as its gateway is clear. Nothing stops the logger at an open gate, so on foot it is seen from 16 px off and not from 3 (`gate::FOOT_REACH`, *Proposed*), a quarter of a second of walking. That far off it comes last (`gate::later`): whatever the logger stands at has `a` first, and a sign, a kiln, the cabin's door or the yard's spare that would only refuse has it too and says why (`felling::wanted`, one list for this, a cast, a path, planting, saplings and stumps); so does what lies before it, a stump, a path or grass to plant, unless the gate is the very next cell. Wood at hand has both its taps before a gate, shut or open, or any good set down, and the bar names the wood's alone. With wood or goods in the arms a fresh `a` does it at once and nothing is put down.
- **From the seat too.** In the truck, the tractor and on the riding mower `a` opens a shut gate right ahead, before anything else `a` does there, and shuts an open one after everything else and only while no arrow is held, so driving through says nothing. In the drop zone an open one is never offered. Pushing the mower, `a` opens one and does not shut it, since the mower is held out into the gateway.
- **An open gate is ground.** Its cells are walkable kinds of their own that look like the grass, dirt or gravel under them (`gate_grass`, `gate_dirt`, `gate_gravel`). The animals cross it, and a shut one keeps them out or in. No sapling, good or building goes in the gateway.
- **It is not shut on what stands in it**, and the bar says what: wood, the cow, her sled or planter, a vehicle or an animal. Of the cow only her feet count, not the wide box she is touched in, so she may graze or stand right beside it. What a trailer or the cow has yet to walk over counts too; the way already walked does not, so she is led in, let go and shut in at once. Of the cow's nothing walks it again: a gate or a building may stand on it, and only the log on her sled is still drawn lying along it, so it does not swing as one does. The jinker's, which its dolly rolls back along, is forgotten as the gate shuts (`jinker::forget`).
- **A fault older than this, mended.** A good set down behind an empty jinker could stand on the trail its dolly rolls back along when a giant is winched on. That trail is forgotten there as well, and once more as the giant comes on, for a sapling planted or a building raised on it.
- **Another, of the cow's.** A building begun on a lot she had just been led across stood on the way she came, which failed a check. It may now, as a gate may, and a lot she or her sled has yet to walk over is not clear.
- **A cow beside a fence.** With her ahead of the logger `a` is hers, and facing the fence or a gate with her only beside them it is the fence's (`cow::ahead`): the box she is touched in is wide, and she grazes right inside the gate. The bar used to say both, and the tap did nothing. A menu's zone beside a good set down is not named either while the good is faced.
- **The bar.** Leading the cow at a gate the way to let go of her is always named, and at any gate `hold Z pick up` goes first where the line is too long, then what is only said. A truck parked at a shut gate is not offered while the gate is faced.
- **The ground's edges.** Two more kinds among the ground's ranks move the edge between grass and dirt by a pixel here and there, about a hundred pixels on some screens and none on others.
- **In a save.** `open` on each good set down, shut in a save from before. No version bump.
- **Checked.** `tests/gate.rs`, from the start `gated`: made, set down each way, opened and shut from every place along it, lifted, what holds it, the cow led in and shut in, the jinker's trail, full hands, every vehicle through both gates both ways, straight and slid along the fence, the seats' keys, the drop zone, the cow by a fence, the bar's widths, the animals, the drawing and the save; and from every start on foot, an open gate ahead is named just when `a` is its own.

Turned down: a gate three cells wide, which nothing needs; one that opens by itself as something comes near, which would let the animals through; an open leaf that is solid, which could trap something; the ground's own kinds under an open gate, which would let a tree be planted in the gateway; and refusing to shut on the cow's old trail, which would stop the very thing it is for.

## D121. A pasture for the cow

**Decided in shape** (2026-12-29) by the designer, from players' feedback read with the engine's `cargo feedback`, at "you can work on any logger changes you think we should make / add"; the agent chose the rest, for the designer to judge in play. The player's words: "Ability to let cow graze in fenced in area". Built on branch `pasture`.

- **What was missing.** The cow let go stands where it is, hitched to its sled, until it is led again (D27). A fence round it changed nothing.
- **Let go on ground that is closed in, it is unhitched and grazes.** The sled or the planter stays exactly where it stands. The cow moos, then ambles from spot to spot with its head down at the grass, looking up now and then.
- **Shut in where it stands, it begins by itself.** The natural order is to lead it in, let go, walk out and shut the gate, and the gate is still open at the let-go. So the ground is looked at twice a second, and the moo answers the gate from where the cow is.
- **What closes ground in** is anything solid: fences, a shut gate (D120), water, trees, buildings, the map's edge. It is a pasture from 9 cells to 800, about a screen, and never with the rail line in it, where the cow could hold a train. *Proposed*, as are its pace, 15 px a second, and its rests, 4 to 15 seconds.
- **Its lead taken, it is hitched again**, the sled or the planter behind it in one step, with the sound of the yard's swap (D73). It waits for a logger who faces it within reach.
- **The gate opened, it stands** where it is, on its way to a spot or not; with a post lifted out, within half a second. It never walks out, and goes on once the gate is shut. It picks no spot in a gateway, and stopped in one it steps out of it, by night, with the ground open and with the logger facing it too, so a gate is never held open by it for good.
- **What it keeps off:** wood on the ground, the vehicles and what they tow, its sled and the logger. Let go on wood it walks off it. Nothing is planted or set down on it or its sled, as before.
- **Night and the seasons.** At night it stands. It ambles in winter too, with its head up, since there is no grass to eat.
- **No new button.** On closed-in ground the bar says `X graze here` in place of `X let go`, and `let go` again where the line would be too long.
- **The cow let go keeps no old trail**, in the open too. Up to 64 px of the way it had come lay behind an empty sled, unseen, and refused a post or a sapling there.
- **Winter's bar.** With the planter behind the cow, `ground too hard to plant` pushed the keys off a full line, letting go among them. What is only said now shows where there is room.
- **In a save.** Where the cow and its sled stand, `Kept::pasture`. A load puts them back once everything stands, unless the ground is not closed in any more or a vehicle now stands there; then the cow is in the yard, where a load has always put it. No version bump.
- **No `Rng`.** Its spots and rests come from a hash of the day and the step, as its moos do, so no order changes.
- **Checked.** `tests/pasture.rs`, from the start `pasture`: led in by a real gate, let go and shut in from outside; a gap in the fence; the gate opened; every place in the gateway; two pastures joined by a gate; the lead taken with the sled and the planter; what it keeps off; what counts as closed in; night and winter; the bar's widths; the drawing; the save.

Turned down: the sled staying hitched, which the cow would drag round the pen and walk through at every turn; fetching and hitching the sled by hand, a third state with hints of its own and a sled to forget in a field; sending the sled to the yard; deciding only as the lead is let go, when the gate is usually still open; a fence or a gate being required, when a pond's shore or a barn's wall does as well; making the cow one of the wildlife, which startle and leave; and milk, feeding or mown patches where it grazed, more than was asked, and chores.

## D122. The time played

**Decided** (2026-12-30) by the designer, of every game in the launcher, the engine's A226: "can we show time played for each game? i don't want just how long it was opened, because if i pause a game or i am in the menu, it should not count that as play time", and "Start with Logger".

- **The engine counts it** and leaves out what it draws or knows: the menu, the title screen, and the window behind another.
- **The game leaves out the ending's two pages**, what was built and the credits, which wait for a press: `Game::in_play`, by `ending::page_waits`. The words before them are play.
- **All else is play**: the warehouse's menu, the map screen, the book, a talk, and the night's fade.

Turned down: leaving out the logger's own menus. Orders, the shop and the map are how the game is played.

## D123. The menu is the cabin's wall

**Decided** (2026-12-31) by the designer, who picked it from two pictures of the menu Esc opens (the other had the rows as logs on a pile), and asked for the picks to be built: "Build all your picks".

- **The calendar has the rows**, ruled like its days, the one chosen marked in red, with the day over them, a tree of the season and the season's name. The rows and what they do stay the engine's (its A201).
- **The window shows the woods**, or the town, as they are, not dimmed: `draw::outside` from a camera of the window's own, the logger in its lower left pane, clear of the bars, and nothing past the map's edges.
- **Under the window** are the money and the asks done, the map screen's `Asks` line (D118). What the menu says, such as that unsaved play is lost, is on a slip pinned over the asks.
- **The title screen and the controls** take the calendar's paper, red and ink.
