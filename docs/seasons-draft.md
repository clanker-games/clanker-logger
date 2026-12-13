# Seasons (D96 draft)

> **Built (2026-12-13):** M19a, with the designer's answers: winter first, planting refused in winter, fall's light rain, puddles, darker dirt and the walk at about 70% on wet ground, and an outfit a season (D96 in `decisions.md`). And M20, with no pickup at all on an empty coal bin (D97). M19b and M19d are not built.

A draft for the designer to mark up, from "Thoughts on adding weather seasons to the game?" and "Draft the seasons design" (2026-12-13). A second idea, the train running on charcoal, is in its own section near the end. Nothing here is built. Every part is *Proposed* until the designer says otherwise, and the questions at the end each carry the default a build would take. D95 is the first day's lesson, so this is D96.

## Why seasons fit

Logging has always run on the year. Loggers cut most in winter, when frozen ground and snow let a team drag logs out on sleds and iced roads. Spring brought mud season, when the roads gave way and work slowed, and the spring drive, when high water carried the winter's logs down the river to the mill. Summer and fall were for planting, building and selling.

Logger already has every piece that story needs: the cow and its sled, the truck on dirt and gravel, the river drive to the mill (D77), saplings and acorns that grow by mornings (D31, D87), a lawn that grows back (D91), a town with a weekly rhythm (market day, show night, church morning) and a kiln that makes charcoal (D86). Seasons give each of those a time when it matters most, so the year has a shape and the player has a reason to plan a week ahead.

The rule this draft holds to: **a season changes what is worth doing, never takes something away for good.** Pillar 2 stays: no failure state, no upkeep, nothing that stalls without the player seeing why. A season can make one thing easier and another slower, but no season stops the core loop.

## What Logger has now

Read from `main` at 7f44070 (588 tests).

- **No calendar.** `Clock` keeps `day`, a count from 1, and `tick`, the steps since morning. A day is 15 minutes (`[clock]` 600 s day, 60 dusk, 180 night, 60 dawn), and `clock::hour` maps it to a 6 am to 6 am face for the town clock.
- **A week already.** Market day is every 7th day once Rosa's market is done (`quests::MARKET_EVERY`), show night 3 days after it, church morning 5 days after (D88). The acorn and maple shelf refills weekly (D87).
- **Mornings drive growth.** `clock::morning` grows every sapling a stage (`planting::grow`; pine 4 mornings, maple 12, oak 30), refills the seed shelf, raises the barn and the shed, fires the kilns, stands the town's projects, and grows the lawn back after `[lawn] days` (7).
- **Speeds are whole pixels a step.** The walk is 1 a step, the loaded walk 1 every other step, the truck 2 a step on any ground (D43), the tractor 1 a step. Any change of speed has to stay on that beat.
- **Light.** `clock::draw_lights` opens the engine's light layer with `lights_max` (D93). Day is white ambient; dusk, night and dawn are tints.
- **Breezy days** (D71) are already a kind of weather: a day is breezy by a hash of its count, nothing is kept, and the woods sway.
- **Art.** Text sprites in a palette of exactly 32 colors (`assets/palette.txt`, full). The ground is drawn by `d.tiles(&world.map)` in `draw.rs`, the trees and figures after it, sorted by their feet. The maple's crown is drawn in the grass keys (`b`, `c`); the pine's in its own (`e`, `f`, `g`).
- **The engine can recolor a layer.** `d.layer()` … `end_layer().grade(&[(from, to), ...])` swaps palette keys for everything drawn in that layer and stays in the palette (engine guide, "Layers and effects").
- **Saves** keep `Clock::day` (`save::Kept`, version 2).

## The calendar

- **Four seasons of 7 days**, one market week each: spring, summer, fall, winter, then spring again. A year is 28 days, about 7 hours of play. The length is `[seasons] days` in the tuning.
- **Day 1 is the first day of spring.** The season is worked out from the day's count, `(day - 1) / days % 4`, so a save needs nothing new and keeps version 2. A save from before seasons opens in whatever season its day falls in.
- **Shown where the day is shown.** The menu's title reads "Spring 3" for the third day of spring, and "Spring 3 dusk" after dark, in place of "Day 17". The map screen says the season and how many days are left in it.
- **The turn.** The first morning of a season brings a notice above the hint bar, as a new item on sale does (D89): "Summer: grass grows fast". It is heard as a soft tone, the morning's.
- **The day stays 15 minutes all year.** Shorter winter days would move dusk, and dusk is when the townsfolk go home, show night starts and lamps light. Left as an open question.

## What each season changes

Each line says what it changes in play first. The milestone that builds it is in brackets.

### Spring

- **Planting season.** Saplings grow as now. The warehouse's saplings sell at half price and the seed shelf holds twice its count (M19b).
- **Mud.** The truck goes 1 a step instead of 2 on grass and dirt, and its usual 2 a step on gravel, paving and the bridges. The yard and the tracks are dirt, so the gravel roads, the rail and the river earn their keep. The tractor and the cow are not slowed (M19b).
- **The spring drive.** High water: logs float down the river from the mill twice as fast (`[mill] drift`) (M19b).
- **Look.** Bright grass, fresh light green on the maples, more birdsong (M19a for the grass and leaves, M19d for the birds).

### Summer

- **Grass grows fast.** Mown grass grows back in 4 mornings instead of 7, so the mowers have work (M19a).
- **Building season.** The workshop's goods sell for a quarter more at the general store, on top of market day's half again (M19b).
- **Look.** The palette as it is today: the game's art is summer already.

### Fall

- **Maple's season.** Maple orders drawn in fall pay half again, and the board marks them "in season". The maples turn orange and red (M19a for the color, M19b for the pay).
- **Leaves.** On a breezy day (D71) many more leaves blow off the maples (M19d).
- **Harvest fair.** Fall's market day is the harvest fair: stalls dressed in squash and corn, the townsfolk with a line for it (M19d).

### Winter

- **Frozen ground, the logger's season.** The cow's sled slides: led with a log on it, the logger walks at the walk's pace, not the loaded one. That is the historical reason loggers cut in winter, and it makes the cow worth keeping after the tractor (M19a).
- **Nothing grows.** Saplings, young maples and acorns rest: no stage each morning until spring. A young tree under snow shows it, the planting hint says "grows in spring", and the map screen's young oak dot is greyed. Mown grass stays mown under the snow (M19a).
- **Charcoal and firewood.** Charcoal sells for half again; short pine pieces of 1 m or less, which only sell as scrap today, are bought by the general store as firewood at $5 a piece (M19b).
- **Look.** Snow on the ground, pines dark against it, maples bare (M19a snow on the ground and graded maples; M19d bare maples drawn).
- **Fewer animals.** Fewer birds, no birdsong by day, foxes and deer as now (M19d).

## What it touches

| System | What changes | Where |
|---|---|---|
| Clock | `season(world)`, the menu's label, the turn's notice and sound | `clock.rs`, `menu.rs`, `tips.rs`, `sounds.toml` |
| Growth | no stage in winter | `planting::grow`, `clock::morning` |
| Lawn | days by season, none in winter | `lawn::morning`, `[lawn]` |
| Hauling | the sled at the walk pace in winter | `haul.rs`, `cow.rs` |
| Truck | 1 a step on grass and dirt in spring | `truck::drive` |
| River | spring drift doubled | `mill::step` |
| Orders and prices | in-season pay when an order is drawn; goods, charcoal, saplings, firewood | `orders.rs`, `workshop.rs`, `shop.rs`, `[seasons]` |
| Town | harvest fair, lines by season, winter lamps | `folk.rs`, `town.rs`, `docs/townsfolk.md` |
| Wildlife | counts and songs by season | `animals.rs` |
| Art | the ground's grade, seasonal tree sprites | `draw.rs`, `assets/world.sprites`, a script |
| Save | nothing: the season comes from the day | `save.rs` unchanged, version 2 |
| Tuning | a `[seasons]` table: days, the shares, the lawn's days | `tuning.toml` |

The order of the morning's bookkeeping matters: the season of a morning is the new day's, so the first morning of winter is the first that grows nothing, and the first of spring grows again.

## The art

- **The ground by a grade.** Draw `d.tiles` (and the lawn's stripes) inside one layer and grade it by season: spring lifts the grass a shade, summer is as now, fall steps it toward yellow-brown, winter swaps the grass ramp for snow. The town's ground takes the same grade. No new tiles, and it stays in the palette.
- **Snow needs a light ramp.** Shadows step a pixel darker along its ramp (D20), and cream (`w`) is in no ramp, so snow drawn as cream would lose every shadow. The palette is full at 32. The first try: snow as the stone ramp with cream at its light end (`ramp stone o p q w`), judged in shots. If that reads grey, the engine could take a second palette for a layer, which is an engine change.
- **Trees by sprite, not grade.** The maple's crown shares the grass's keys, and the figures are drawn sorted among the trees, so one grade cannot turn the maples without turning the grass, the cow's grass, the garden and the logger's surroundings with them. So the trees get seasonal frames: `maple_spring`, `maple_fall`, `maple_winter`, made by a script from today's sprites by swapping keys, as the other `scripts/make_*.py` do, and touched up by hand later. Pines stay green all year, with a snow-capped frame for winter.
- **Weather draws over everything** (M19c): rain as short streaks, snow as drifting flakes, both like the wind's streaks (D71), from a hash and the clock, so nothing is kept.

## Milestones

### M19a. The year turns

The calendar, the look and what grows.

- `season`, `[seasons] days` 7, the menu's "Spring 3", the turn's notice and tone.
- The ground's grade for each season, and the maple's and pine's seasonal frames.
- Winter: no growth, the lawn kept, the sled at the walk's pace.
- Summer: the lawn back in 4 mornings.
- Starts `spring`, `summer`, `fall`, `winter` for the designer to walk each look.

Ends when a test, from a new game, sleeps through 28 mornings and sees the four seasons turn on days 8, 15 and 22 and spring come back on day 29, each with its notice; a pine sapling planted on day 21, the last of fall, is still a sprout on day 28 and a stage taller on day 29; grass mown on day 23 is still mown on day 29; leading the cow with a log on day 22 walks 1 a step and on day 15 1 every other step; and shots of each season's start show the ground and the maples changed.

### M19b. What each season is for

Prices and ground: the reasons to plan.

- Fall maple orders at half again, marked "in season" on the board.
- Spring: saplings at half price, the seed shelf doubled, mud on grass and dirt for the truck, the river drive doubled.
- Summer: the workshop's goods a quarter more.
- Winter: charcoal half again, short pine as firewood at the general store.

Ends when a test buys saplings in spring and in summer and pays half in spring; a maple order drawn in fall pays half again over one drawn in summer; the truck takes twice as long over the same dirt in spring as in summer and the same time on the gravel road; and a log from the mill reaches the boom in half the time in spring.

### M19c. Weather days

Like the wind's breezy days, a day's weather is a hash of its count, and nothing is kept.

- Rain some days in spring and fall: streaks, a darker ambient, the sound of rain, animals fewer.
- Snow some days in winter: flakes drifting west with the wind, the ground a shade whiter after.
- Clear days the rest. Weather changes nothing in play.

Ends when a test finds each weather on the day its hash says, and a shot of each.

### M19d. The town and the woods through the year

- Seasonal lines for each of the townsfolk in `docs/townsfolk.md`.
- The harvest fair on fall's market day; wreaths and lit windows on the square in winter.
- Bare maples drawn by hand, leaves off the maples on fall's breezy days.
- Fewer birds in winter, more song in spring.

Ends when a test walks the square on fall's market day and in winter and finds each.

### Later, if wanted

- **An ice road.** In winter the ford freezes and the truck can cross it, a winter shortcut to the far bank.
- **Shorter winter days.** Winter with a longer night, once the town's schedules can follow a moving dusk.
- **Seasonal goods.** Maple syrup from the far bank in spring, Christmas trees from young pines in winter.

## Also: the train on charcoal

Added at "Can we also make the train require charcoal to run? This gives another purpose to the charcoal maker. … Not needing a lot of charcol, don't want a chore, just a fun use case" and "Add it to the doc" (2026-12-13). It stands apart from the seasons and can be built before or after them. Design only, nothing built.

### What the code does today

- **The train is the line's, not the logger's.** A train of 4 flatcars passes every 3 minutes whether or not anything is bought (`rail.rs`, `[rail] every` 180 s, `speed` 2 a step, `slow_speed` 1 a step near a stop). It closes the crossing while it passes.
- **The station is where the logger uses it** (D66, D74, D85). Once the station is bought ($4,000), a northbound train stops at the siding when the flatcar has logs (`station::shippable`), takes as many as the log deck by the homestead's crossing has room for (`station::ship`), and lays them there (`station::arrive`). The second and third flatcars add 6 logs each.
- **Charcoal has one use.** The old kiln at the cabin makes 2 bags a firing, the big kiln at home 12 (D86, `[kiln]`). A bag is `Good::Charcoal`, carried 2 to an armful, sold at the general store for $20, or kept on the warehouse's shelf.

So "the train needs charcoal" fits best as the station's service: the logger's logs ride the train on the logger's charcoal. The passing trains that carry nothing of the logger's are left as they are, so an empty bin never closes the crossing for longer or holds up anything else.

### The proposal

- **A coal bin at the station.** A small bin beside the depot, drawn with the bags in it. `a` in the station's zone with charcoal in the arms tips the armful in; the truck parked by the zone unloads bags into it as it unloads logs onto the car (`station::take`). It holds 6 bags.
- **A bag is about 10 trips.** Each time a northbound train stops and takes logs off the car, it takes a tenth of a bag. One big kiln firing (12 bags) is more than 100 trips: a top-up every so often, never a chore.
- **Empty means slow, not stuck.** With the bin empty the train still stops and still takes the logs, but runs the haul home at half speed, 1 a step, so the logs reach the log deck later. With charcoal it runs at today's 2 a step, and its smoke is thicker. Nothing is ever refused for want of charcoal.
- **One readout.** The bin's sprite shows how full it is, and the hint bar at the station reads "coal: 7 trips". The map screen's station mark says "no coal" when the bin is empty.
- **A first hint.** The first time a loaded train leaves on an empty bin, a one-time tip (D89) says "The train runs slow with no coal. Charcoal from a kiln fills the station's bin."
- **Kept.** The bin's count goes in the save as a new field that defaults to 0, so no version bump.

### Milestone M20. The train on charcoal

Ends when a test, from the station with logs on the car and an empty bin, sees the train take them and reach the log deck at 1 a step; puts 2 bags in the bin and sees the next loaded train run at 2 a step and the bin show 19 trips left; and a save and load keep the bin's count.

### Its open questions

10. **Empty bin: half speed or every other train?** Default half speed on the haul home. The other way: with no coal, only every other northbound train stops for the car.
11. **Does a new station come with coal?** Default one bag in the bin when bought, so the first trips run at full speed and the bin's first top-up teaches it. A station bought in an old save gets the same bag on load.
12. **10 trips a bag, 6 bags a bin.** First guesses for the designer to judge in a `[station]` tuning line.
13. **The passing trains.** Default unchanged. They could run slow too when the bin is empty, but that would hold the crossing at home closed longer for nothing the logger did.

## Risks

- **It touches a lot.** Growth, lawn, hauling, the truck, the river, prices, town and art. Split into four milestones so each is a small review.
- **Tests and starts that set a day.** Some starts set `clock.day` (`scenarios.rs`), and a day past 7 lands outside spring. M19a gives each start its season on purpose, and the tests of today's art keep a summer day.
- **Winter feeling like a pause.** Nothing grows for a week. Winter has the sled, charcoal and firewood so it has its own work. If it still feels empty, winter growth could slow rather than stop.
- **Mud feeling like a punishment.** It is the one change that slows something the player owns. It is kept to the truck, off gravel, in one season, and it is in M19b so M19a can be judged without it.
- **The palette is full.** Snow has to borrow a ramp, and the maples' fall colors borrow the yellow and red ramps of the cap and the flannel. It may need a palette change, or an engine change for a second palette.

## Open questions

Each with the default a build would take.

1. **How long is a season?** Default 7 days, one market week, a 28-day year of about 7 hours. Longer (14 days) makes each season feel like a stretch of work but a year takes 14 hours.
2. **Does winter stop growth?** Default yes for saplings, maples, acorns and the lawn, shown on the trees and the hint. The other choice is half speed.
3. **Spring mud for the truck?** Default yes, 1 a step on grass and dirt, gravel unchanged. Or no mud at all.
4. **Which season does a new game start in?** Default spring, so planting comes early. Summer starts on today's look.
5. **Does the day get shorter in winter?** Default no, 15 minutes all year.
6. **The in-season prices.** Default fall maple half again, winter charcoal half again and firewood $5 a piece, summer goods a quarter more, spring saplings at half price.
7. **Does the river freeze in winter?** Default no: the mill and the river drive work all year, so nothing stalls.
8. **Planting in winter.** Default allowed: the sapling rests and grows in spring. Or refused on frozen ground.
9. **Weather in play.** Default looks and sound only. Rain could slow the truck as mud does, but that is a second slowdown.
