# Logger: design

What the game is. Why each call was made, and what was turned down, is in [decisions.md](decisions.md), cited here as D1, D2 and so on. What gets built when is in [plan.md](plan.md).

Each part is tagged:

- **Decided**: the designer chose it. Build on it.
- **Proposed**: came out of design talk and fits the pillars, but the designer has not confirmed it. Ask before building on it, and move it to Decided or drop it once answered.
- **Open**: no answer yet. The list is at the end.

## The pitch

A cozy, top-down 2D logging game. You start with an axe and a patch of woods beside your warehouse. You fell trees, cut them to length and haul them in to fill orders. Each purchase, a cow, a truck, a tractor, a rail station, lets you reach farther and move more wood, but you are always the one doing it. **Decided** (D1, D3)

## Pillars

1. **You do it yourself.** Nothing is automated. You drive the truck and steer the tractor into the tree. Progress shows as more wood a trip and more map in reach, not as less to do. **Decided** (D3)
2. **Nothing fights you.** No physics, no upkeep timers, no failure state. A trunk lands where the preview said, stumps never block, and staying out late is not punished. **Decided** for physics, the preview, stumps and staying out late (D2, D17, D8, D29); **Proposed** for upkeep (D12)
3. **Reach is the progression.** The good timber is far away. Each upgrade opens ground you could already see. **Proposed** (D15)
4. **One place, known well.** A single handmade map, with its gates in fixed places: the ford, the broken bridge, the rail line. **Decided** (D4, D6, D7)

## The core loop

1. Go out to a tree.
2. Fell it.
3. Buck the trunk into lengths that fit an order.
4. Haul the pieces, or the whole log, to the warehouse.
5. At the warehouse, fill orders, sell what is left and buy upgrades.
6. Go farther.

## The warehouse

**Decided** (D5): a building on the map with a drop zone and a menu. You never walk around inside it or manage it directly. It has upgrades for its size, an orders board and the shop.

- **Stock.** Wood you drop off waits here, up to the warehouse's capacity, counted in pieces of any length, 12 to start. A full warehouse refuses the drop. **Decided** (D24). Capacity is an upgrade: the shop's bigger warehouse adds 6. **Decided** (D26). Two more follow it, each on sale once the one before it is owned: +12 for $600 (30 in all) and +18 for $1,500 (48 in all), so stock can be built up before the orders are worked through; the woodpile goes on round the warehouse's west side. **Decided** (D68). A whole log off the sled goes in as one piece, where for now it only sells as scrap. **Decided** (D27)
- **The drop zone** is a patch of the yard in front of the door, outlined on the ground. Carrying a piece in it, `a` puts the piece into stock, and the stock shows as a woodpile beside the warehouse. **Decided** (D24)
- **The menu.** In the drop zone with empty hands, `a` opens it and you stand still. It has three tabs, the orders, the stock and the shop, and shows your money. Left and right turn the tabs, up and down pick a row, `a` acts on the row and `b` closes it. **Decided** (D26); up from the first row picks the last and down from the last the first, and every row stays inside the panel, a long tab scrolling. **Decided** (D81)
- **Orders.** Each names a species, a length, a count and the pay, such as "12 oak, 3 m, $240". Filling one takes the wood from stock. **Decided** (D16). The board holds 3 for each species it knows: 3 of pine, and once maple is known 3 of maple under them (D61). An order is filled all at once, when the stock holds its whole count of pieces of exactly its length, and pays in full; short, it is refused. A filled order is replaced at once by a new one of the same species, of a length no other order of it asks for. **Decided** (D26, D61). Pine orders ask for 2 to 4 pieces of 2 to 4 m and pay $10 a meter. *Chosen for M5*. Maple orders pay $40 a meter; the board asks for pine until a maple piece first reaches stock, and from then on keeps 3 maple orders beside the 3 of pine, so either wood always has orders. **Decided** (D47, D61)
- **Leftovers.** Any piece in stock, offcuts included, sells as scrap from the menu, one at a time, at a low rate: $2 a meter of pine, a fifth of an order's, and $8 of maple. **Decided** (D26, D47, D61)
- **Money** is whole dollars, from orders and scrap, spent at the shop. **Decided** (D26)
- **Shop.** Equipment, repairs to the world (the bridge), buildings (cabins, the station). *Decided*. Its first items are the cow and its sled, $500, and the bigger warehouse, $150; each is bought once, and a purchase without the money is refused. **Decided** (D26); the prices are *Chosen for M5*. *Proposed* (D45): equipment bought once moves to the town's shopfronts, and the warehouse keeps saplings and its own upgrades. Each item says what it does in a line or two at the menu's foot, for the row picked. **Decided** (D48)
- Orders never fail. The unfilled order that has waited longest rotates off in the bookkeeping of a morning you sleep to, and a new one takes its row. **Decided** (D29)

## Wood

- Species get better farther from home. *Proposed* (D15). Pine at the homestead, oak in the near woods and, older and longer, in the hills, maple across the river, cedar on the far ridge. **Decided** (D40)
- Maple, the far bank's wood: four times pine's pay (D61), a meter weighs 30 kg against pine's 20, so 2.5 m lifts by hand, and its trunks are 10 to 14 m. **Decided** (D47). Built (M12): a round crown on a grey trunk.
- A felled trunk has a species and a length in meters, about 6 to 14 m by species and age. *Proposed*. A meter is 4 px, and a pine is 8 to 11 m by a hash of the tree. **Decided** (D19)
- **Bucking** cuts a trunk into pieces at points you choose. A piece is an item with a species and a length. An 11 m trunk and an order for 3 m pieces give 3 + 3 + 3 and a 2 m offcut, which is scrap. Cutting to order is a small puzzle, not a chore. **Decided** (D16)
- Bucking controls: standing on or facing a trunk, with no tree in reach, `a` opens cut mode. The mark starts at the half meter nearest the logger, and the arrows along the trunk (left and right for one lying east to west, up and down for one lying north to south) slide it in 0.5 m steps, past cuts already made; held, they repeat. A cut takes a few swings of the axe, 3 with the axe, and holding `a` keeps swinging. `b` leaves. While the mark is out, the lengths the cut would make show beside it as text, and ticks mark each meter from the cut or end before it; the lengths the orders on the board ask for join them as yellow ticks, measured from the same cut or end. **Decided** (D22)
- A piece can be cut again, down to 0.5 m, but the crown's tip is never cut shorter than 2 m. *Chosen for M3* (D22)

## Felling

- A tree takes a number of chops; the tool sets how many and how fast. With the axe a pine takes 6, each press of `a` one swing of about 0.4 s, and holding `a` keeps swinging. **Decided** (D18)
- While you face a tree in reach, a ghost shows where the trunk will land: the grid cells it will cover in the direction you face. If any of them holds a standing tree, a building, water, another felled trunk or the rail line, or is off the map or under the logger, the cow or its sled, that direction is blocked: the ghost turns red and the last chop is refused, so you pick another side. The chops before it still land. A tree never hangs up, rolls or lands somewhere you did not choose. **Decided** (D17)
- The trunk lies on the grid, one cell wide, its butt at the stump, and a stump stays in the tree's cell. A stump is decoration only and has no collision. **Decided** (D8). It goes only when a sapling is planted in its tree cell or the stump grinder grinds it away (D49).

## Hauling

- **By hand.** **Decided** as the start: you cut the trunk smaller so you can carry it. **Decided** (D23): one piece at a time, on the shoulder, up to a weight limit; a piece weighs its length times its species' weight a meter, so a pine piece of up to 4 m lifts, and heavier species carry shorter. Over half the limit (a pine piece over 2 m) you walk at half speed, 30 px/s, the one slower speed that keeps the even beat (D21).
- At a piece, a tap of `a` opens cut mode and holding `a` (0.3 s) lifts it, so every piece can still be cut. Too heavy, the lift is refused. Carrying, `a` in the drop zone delivers and `b` puts the piece down on the ground in front of you, the way you face, where a ghost shows it will lie; red, it is blocked as a fall is, and refused. With your hands full you do not chop or cut. **Decided** (D23)
- **Cow and sled.** **Decided**: the cow pulls a full log. **Decided** (D27): you lead it. Bought, it stands in the yard; `a` at it takes its lead, and it follows the exact trail you walked, the sled behind it, colliding with nothing, so it goes through the dense woods and you walk through it. `b`, with empty hands and an empty sled, lets go, and it stands where it is, on pieces too: facing a cow you could lead, `a` takes its lead before any piece at hand, so one let go on logs is never stuck there (a fix, 2026-12-02). Leading it you still chop, cut and carry.
- **The sled** takes what you cannot lift, one log at a time: leading the cow, holding `a` at a piece over your limit puts it on the sled, a whole trunk too. With an empty sled you walk at full speed; with a log on it, at half speed, as with a heavy piece in your arms. `b` puts the log down in front of you, where the ghost shows, anywhere, the yard included, to be bucked there, and `a` in the drop zone puts it into stock whole. **Decided** (D27). The cow keeps 16 px of trail behind you and the sled 14 behind it. *Chosen for M6*
- **The seed planter.** **Decided** (D73): $400 at the farm once the cow is owned. Whichever of the sled and the planter is not hitched waits on the dirt below the cow's spot in the yard, and leading the cow there `a` swaps them, refused with a log on the sled. Leading the cow with the planter, holding Shift walks the logger straight on the way they face, the arrows doing nothing until it is let go, and the planter plants a sapling from the hands in every second tree cell it passes, once past where Shift was pressed, passing quietly over cells that take none.
- The cow wades the ford behind the logger, a log on the sled or not. **Decided** (D47). *Proposed* (D12): it needs no feeding.
- **Small truck.** **Decided**. **Decided** (D39): it carries bucked pieces only, several at a time, loaded by hand as you carry them; whole logs stay the cow's. Something that lifts logs onto it may come late in the game. It goes anywhere open at one speed (D43: the designer took the slowdown on grass out until something needs it), never only on roads, and it cannot take the ford. It must never get stuck among trees; how is *Open* (question 9). *Built for the designer to judge* (D41): its box is long the way it faces and turns only where it fits, so it can always go back the way it came; 120 px/s on any ground, and a diagonal drives it on both axes at once (D43); a bed of 6; $800. **Decided** (D67): a small trailer, $800 at the garage once the truck is owned, hitched behind it for good, adds a second stack of 6 loads, pieces or goods, so the truck holds 12; it follows the truck's path at home and stands behind it on the town's street.
- **The passing train.** **Decided** (D28): the line that crosses the homestead carries a train every 3 minutes, the first 30 s after the start, north and south by turns, to look at only. Bells ring at the crossing a few seconds before it comes, and from then until it has passed no one steps onto the track; the train stops short of anyone, the cow or the sled already on it and waits until they are clear. It trails smoke that drifts west over the woods, seen from the yard. With days (D29) it passes at the same five times each day. On the wider map, "a few seconds before it comes" and "until it has passed" are counted at the crossing: the bells ring as long before the train reaches it whichever way it runs, a train from the far edge running onto the map silently until then, and the track opens once its tail is past the crossing. *Chosen for M11a* (D42), for the designer to judge.
- **Rail station.** **Decided**: a late purchase far from the warehouse that ships wood back. **Decided** (D66): it moves logs only, never you. Bought for $4,000 at a sign on its site, far south on the line over the river, it stands at once: a depot, a siding with a flatcar on it, and a loading zone beside the car. In the zone `a` loads the car as the drop zone fills stock: the piece carried, the sled's log, the trailer's logs, the grapple's log, the truck's pieces, up to 6 logs of any length. Every northbound train, one every 6 minutes, stops if the car has logs, waits 3 s and takes them all on its last car; ~~the logs go into stock as its tail passes the homestead's crossing, and what the stock has no room for sells as scrap~~. **Decided** (D74): the logs come home to a log deck, not into stock. Buying the station lays the deck at home: 16 by 14 cells of packed dirt west of the track, just north of the crossing, its pines and stumps cleared. The train stops again past the crossing, its last car beside the deck, waits 3 s and lays the logs there, north and south in lanes from the rails west, from the road up; from there the logger brings them to the warehouse as any log, by hand, on the sled, the trailer, the grapple or the truck. The deck holds 32 logs, every log lying on it counted; the train takes no more from the car than the deck has room for, and passes the station by while it is full, the car keeping its logs, and the hint bar in the station's zone says "deck full". A log that no longer fits when the train comes, something left on the deck meanwhile, sells as scrap. The hint bar in the zone says when the next train north comes. **Decided** (D85): the sign stays once the station stands and sells a second flatcar for $3,000 and then a third for $5,000, each 6 logs more, 18 in all. They stand coupled north of the first on a longer siding, a train's car apart, their way cleared of the woods as the log deck's is, and the zone stretches beside them; loading fills the first car, then the second, then the third. The train north stops with its last cars beside them and carries each car's logs home on one of its own. (D7)
- **The mill and the log drive.** **Decided** (D77): the river runs west, and a mill on its north bank at the far east, below the hill road's southern landing, sends logs home down it. Bought for $1,500 (D83) at a sign in its yard, it stands at once: the yard cleared to dirt, the mill, a loading zone beside it and a plank chute from the zone into the water. In the zone `a` puts logs in as the station's zone loads its car: the piece carried, the sled's log, the trailer's logs, the grapple's log, the truck's pieces, any length. Each slides down the chute in turn, once the one before has floated clear, and floats west along the river's middle at 12 pixels a second, about two and a half minutes, under the trestle and the bridge and over the ford, a log never nearer than 4 pixels behind the one ahead. Buying the mill lays the boom at home: a landing of packed dirt on the river's north bank below the barn, 24 by 12 cells, and a skid road 4 cells wide cut to it from the yard through the woods, their trees and stumps cleared as the log deck's are. A boom of chained logs across the river at the landing's west end stops them, and each is hauled onto the landing as it arrives, in lanes east and west from the water up, from the boom's end east. The landing holds 32 logs, every log on it counted, and the mill takes no more than the river and the landing have room for ("river full"); a log with no room waits at the boom, the rest behind it. Sleep lands them all, as many as fit. The hint bar in the zone says how many are on the river and the landing, and on the landing how many lie there and how many are afloat. **Decided** (D78): the sign stands at the head of the yard on the southern landing's dirt, where the hill road ends, in the open; the map screen marks the mill, labeled, at the sign and then at the mill. **Decided** (D83): the mill has its one zone on the north bank and none on the south, so maple is brought over the river by the ford, the bridge or the train before it can go in.
- Anything towed, a sled or a trailer, follows the path its puller took and has no collision of its own, so it cannot snag. **Decided** (D2, D27)
- **Trailer.** **Decided** (D58): bought at the garage once the tractor is owned, $1,000, kept in the barn and swapped for the felling head on the barn's apron with `a`, from the seat. A log trailer of two bunks joined by a reach pole, the logs lying across both, towed on the tractor's path, each bunk following it so it never snags; it takes 3 logs, whole trunks or pieces, by its own winch: from the seat, with a log beside the trailer, `a` held 1 s winches it on. In the drop zone `a` unloads it into stock; on foot, `b` at the trailer ~~rolls the last log off beside it~~ rolls every log off beside it at once (D76), side by side, each a row further from the trailer and a blocked row passed over, to be bucked where they lie.
- **Grapple.** **Decided** (D60): $1,500 at the garage once the tractor is owned, kept in the barn. From the seat, `a` at a log in front of the tractor takes it in its jaws, any log, whole trunks too; driven, it is held out ahead; `a` again puts it into stock in the drop zone, onto the truck's bed (pieces up to 6 m), or down on the ground ahead where a ghost shows.
- **Processor.** **Decided** (D60): $2,000 at the garage once the tractor is owned, kept in the barn. From the seat, `a` at a log in front of the tractor opens cut mode on it; the arrows slide the mark, and `a` held a quarter second cuts there. It does not fell.

## Cutting tools

- **Axe.** **Decided**: what you start with.
- **Bow saw**, faster bucking, then **chainsaw**, faster felling and bucking. **Decided** (D34): the bow saw cuts at the mark in about 0.6 s, half the axe's 1.2 s; the chainsaw fells a pine in about 1 s, against the axe's 2.5 s, and cuts in about 0.3 s. The shop sells the bow saw for $300 and, once it is owned, the chainsaw for $1,200. No button picks a tool: each job takes the best one owned, so the axe fells until the chainsaw comes.
- **Tractor.** **Decided**: for felling. You drive it up to a tree and it fells fast, in the direction you face, by the same preview rule. **Decided** (D56): it needs the barn, built of your timber, and carries one attachment at a time, swapped at the barn: the felling head, which grips and fells a tree in 0.5 s while `a` is held, by the same ghost; the trailer, with its own winch (D58); the grapple; and the processor, which cuts at the mark you slide, near-instantly (Open question 3). **Decided** (D60): on the barn's apron, `a` puts on the next attachment owned, head, trailer, grapple, processor in turn, never while one holds logs. **Decided** (D64): it has a front and a rear, each carrying an attachment or none: the head, the grapple, the processor and the stump grinder on either, the trailer behind only. `a` works the front's and Shift the rear's, each the way its end faces. Within a cell of the apron, `a` cycles the front and Shift the rear, through what is owned and then none. The stump grinder, $1,500 at the garage, grinds a stump at its end away in half a second while its key is held. The trailer takes 4 logs. It drives as the truck does, at the walk's pace, and cannot take the ford. $3,000 at the garage, once the barn stands.

## Progression

**Decided**: hand, then cow, then small truck for hauling, with the tractor for felling. You still drive each one yourself.

*Proposed* (D14): cutting and hauling are two tracks, priced so your next purchase is usually on the one that is behind. Neither track should run far ahead of the other: owning a truck while still swinging an axe by hand is the stretch where games like this die.

First guess at the order:

1. Axe, carrying by hand: the homestead clearing.
2. Cow and sled: the near woods, the ford, and one log at a time from the far bank.
3. Bow saw.
4. Small truck: roads and the hills.
5. Chainsaw.
6. Bridge repair: the truck onto the far bank.
7. Tractor.
8. Rail station: the far ridge ships home.

The barn (D56): **Decided**, $1,500 and 8 pieces of 4 m pine from stock, in the warehouse's menu; it stands on a fixed lot east of the woodpile the next morning, and houses the tractor and its attachments. **Decided** (D100): a building bought with anything on its lot, this one or any other, is not refused: the money and its timber are taken, the lot is roped off, the hint bar says what is in the way, and it begins of itself the moment the lot is clear; nothing more is planted, set down or put down in a roped lot.

Side purchases: warehouse capacity, saplings, the workshop (D53), roads, and a stump grinder for a tidy clearing, cosmetic only. *Proposed*. The stump grinder: **Decided** (D49), $1,000 at the hardware store, a money sink for tidiness; facing a stump, `a` grinds it away in about 2 s, held, leaving grass.

Every tool keeps a use after the next one arrives. *Proposed* (D13). The axe keeps felling while the bow saw is the best saw. **Decided** (D34)

## The map

**Decided**: one premade map, with the difficulty placed by hand (D4). The bridge is in a fixed place, broken down, and you pay to repair it (D6). A railroad already crosses your land (D7).

**Decided** (D39): the map grows past the homestead's 100×70 cells before the truck is built, so a truck has somewhere to go: the woods beyond the clearing, a road, and the ground the truck is for.

**Decided** (D40): the layout. The map is about 300×220 cells, 7.5 screens across and about 10 down. The homestead stays as it is, the map's top-left corner, and the way out is a horseshoe: east along the road, south over the river, and west again to the rail line. The hills are on the home side of the river, so the truck has them before the bridge.

| Zone | Where | Wood | Reached by | In it |
|---|---|---|---|---|
| Homestead and its woods | the west, north of the river | pine | on foot | the warehouse, the pond, the south woods; the rail line crosses east of the yard, its train's smoke in view from the start (D28) |
| Near woods | east of the rail line, north of the river | young oak, dense | on foot; the cow | the road east through it, and the old foot trail to the ford |
| Hills | the north-east | old oak, longer trunks, in open stands | the truck, on the hill road | the fork, the hill road's loop, three landings to park, load and turn in |
| River | the whole width, south of all three | | the ford on foot or with the cow; the bridge once repaired | the ford, the broken bridge 30 cells upstream of it, the rail line's trestle |
| Far bank | the south-east | maple | the cow, by the ford; the truck once the bridge is fixed | the logging road, the cabin (D79) |
| Far ridge | the south-west, over the river from the south woods | cedar | the truck, by the logging road | the station site on the rail line |

- The rail line is one straight line, the map's whole height. It crosses the river on a trestle, which no one walks: it is solid, as water is. The station site is on the same line far south, so the train that takes a load passes the homestead's crossing. **Decided** (D40)
- The far ridge is seen early, over the river from the south woods, and reached only round the horseshoe. **Decided** (D40)
- The hills' trees stand in clumps with wide lanes, and the hill road is a loop, so the layout does part of keeping the truck from getting stuck (question 9). **Decided** (D40)
- **Built** (M11a, D42): 300×220 cells, the homestead's corner as it was, the road east to the fork, the hill road's loop with three landings, the road south and the old foot trail down to the river's bank, the river the whole width and the trestle. **Built** (M12, D47): the ford, four cells wide where the old foot trail meets the river, with a trail on to the logging road; the broken bridge on the road south, deck from each bank and a gap between, and its sign; the logging road from the bridge to the station's site, with its spur to the cabin's; and maple on the far bank. Every other zone's trees are pines until their species is built.
- **Decided** (D44): a gravel road, two cells wide, from the yard over the crossing to ten cells past it, where the road east goes on as dirt. The rest of the roads stay dirt. Roads bought or laid by the player wait until going off them costs something (D43).
- The ford is there from the start, so you see the far bank's timber before you can haul much of it. Repairing the bridge buys throughput, not access. **Decided** (D6, D47): the logger wades it at their own pace, loaded or not, the cow behind them; the truck cannot. The bridge is repaired at a sign by its north end for $2,000.
- A trip should take about the same time as you go farther, because each hauling step is faster. *Proposed* (D15)
- Trees near home are cleared, then come back through planting, so the clearing stays useful late in the game. **Decided** (D31)
- **The map screen.** **Decided** (D52): Enter (`start`) opens the whole map over the frame and stops the world until Enter or X closes it. It is drawn from the map's cells as they are, two cells a pixel, all of it from the start, with the town as a box at the far end of the west road. It marks the logger, blinking, in town too; the warehouse as Home; the fork, the landings, the ford, the bridge (red until repaired), the station's and the cabin's sites; and the cow and the truck once bought. On the first day the hint bar says "Enter map" when it says nothing else. **Decided** (D81): under the town's box, the asks taken, each with who asked, how much is handed over or "ready", and what they want; the key under the map takes a second row when it needs one. **Decided** (D99): the town's project taken is listed first, its name with how many parts are brought and a line for each part it still wants; with more than fits over the key, `up` and `down` move the list an entry at a time.

## The town

*Proposed* (D45), the designer's idea with the agent's defaults, recorded at the designer's word. Confirm each part with the designer before a milestone builds on it.

- **A town off the west edge.** A road runs from the yard out the map's west edge, 15 cells away. Going off it fades to the town, and back. The town is a small place of its own, one or two screens, with no timber, so the one map stays the place you learn (pillar 4).
- **Equipment is bought there, from someone.** What is bought once, the cow, the saws, the truck, later the tractor, moves from the warehouse's shop to the town: the cow led home from a farmer, the truck driven back down the west road. Saplings and the bigger warehouse stay in the warehouse's menu.
- **Buyers come for their orders.** An order is filled in the menu as now. Its pieces go to a stack by the west road, and a buyer's truck comes along the road and takes them, to look at only: no deadline, and nothing fails. It stops short of anyone on the road and waits, as the train does (D28), and the west road blocks a fall, as the rail line does, so no trunk lies across it.
- **Quests, later.** Named contracts from the town's people, large orders that change the town when filled. A candidate for the end goal (Open question 2): the town restored with your timber.
- **In slices.** The west road and a one-screen town whose shopfronts open the shop's menu; then the buyer's truck; then quests, with the goal.
- **The first slice.** **Decided** (D46): you go to town on foot, with empty hands, no cow led and not driving, and the edge refuses otherwise and says why. Three shopfronts: a farm sells the cow, a hardware store the bow saw and then the chainsaw, a garage the truck, each with a menu like the warehouse's. The cow and the truck bought there wait at the west road's end on the homestead's side, to be led or driven home. The warehouse keeps the bigger warehouse and saplings. The clock runs on in town. **Built**, for the designer to judge: the road leaves the yard on two rows and narrows round two pines; the town is one screen, a street of three shopfronts with their signs, a pond and pines; the trip is a half-second fade each way, silent.

- **People, homes and a square.** **Decided** (D54): the town is two screens wide, the shop street east and the town square west, paved, with an old shade tree, benches, the well, the notice board and four lamps, and four homes round it. Five people live there, Mabel and Otto, June, Hank and Rosa; each keeps a day, at home at night and out to the spots of their day by day, a bench, the shade, the well, the board, the pond or a shopfront, home at dusk with their windows lit. They walk round what is solid and round the logger, who cannot walk through them. Facing one, `a` talks: their name and a line, a different one each time. The notice board reads blank for now; it is where quests will be posted. **Built**, for the designer to judge: the square's look, the lines, the day's spots and the stroll's speed (`[town] folk_speed`).

- **Quests.** **Decided** (D55), the first slice of "Quests, later": the townsfolk's asks are posted on the notice board on the square, and reading it (`a` facing it) opens its menu, a row an ask: who asks, the workshop's goods they want and how many, the pay, and their note at the foot. `a` takes one, three at most at once. Talking to the one who asked, wherever their day has them, with the goods in the arms, or on the truck's bed at their stop (D59), hands them over: paid more than the general store pays, thanked, and remembered in a line of their talk from then on; short of the goods, they say what they still hope for. **Decided** (D57): each person has a chain of two or three asks from their character sheet (`docs/townsfolk.md`), each posted once the one before is done and the maple ones once maple is known; some ask for logs of a length, brought to the one who asked (D59, once taken from the warehouse's stock), and Otto's clock money toward its face too. Each ask done leaves its mark in the town (a stool, a fence, benches, chairs, a clock on the square, birdhouses, a ring of stools under the old tree, a jetty and a boat, stalls) and changes the townsfolk's days; a line hinting at an ask gives way to one remembering it. Rosa's last brings the market back: every seventh day the stalls are dressed, the townsfolk spend the day on the square and the general store pays half again for goods. What is taken and done is kept in a save. **Built**, for the designer to judge: the pays, and how the marks and market day feel in play.

- **The truck to town, on rails.** **Decided** (D59): the truck, and only it, crosses to town. Driving into the west road's end fades to the town and opens the truck's menu: a Drive tab of its stops (the shopfronts, the homes, the square) and Home, and a Bed tab of its loads, worked with the buttons. The truck drives itself along a lane to the stop chosen, seen, stopping short of anyone in its way, and parks there, solid, with the logger out on foot. At the stop of the one who asked, the Bed tab hands their ask's loads over, and elsewhere takes a load into the arms; at the general store's, the store buys off the bed. Getting back in brings the picker up again, Home among its stops, which fades back to the road's end where driving is by hand again. Walking home while the truck is parked in town is refused. The truck brings loads, logs and goods together; on foot the logger carries one thing in their arms, as a piece is carried (D23), small goods stacking a few, and may walk to town with it. The pack (D53) goes away: goods made go onto the warehouse's shelf, 12 at most, and its Stock tab takes a log or a good out into the arms, or onto the truck's bed at the door; selling wood as scrap moves to a Scrap tab. Birdhouses and fence posts go three at a time, stools two, the rest one, and an armful is one load of the bed's six; it is never set down. Asks (D57) are delivered, in the arms or on the bed, rather than taken from stock, a part at a time if need be, thanked with a count until the last. Turned down for now: a townsperson's moving truck that picks jobs up for less pay. The tractor and the cow stay home. **Built**, for the designer to judge: the shelf's size, the armfuls, the stops and the drive's pace.
- **Long logs out of stock.** **Decided** (D75): the Stock tab takes out a log too heavy to lift (pine over 4 m, maple over 2.5 m) onto what stands at the door, the first of the truck, the tractor's grapple with its jaws empty, the trailer with room and the sled of the cow led; with none there it sets it out on the ground south of the drop zone, a row clear of it, in the clear column nearest the door, the menu staying open for the next. With no room outside it is refused, "no room outside".
- **Town projects and a bigger town.** **Decided in shape** (D88), M18a built: the town's map grows 18 rows south, the street and everything on it where it was, with a dirt lane off the street east of Rosa's home into the new land, where the homes, the nursery and the church will stand. The notice board lists the town's projects under the townsfolk's asks, one taken at a time beside the three: a building from several parts at once, logs of a length and the workshop's goods, brought into a zone before its fenced lot on foot or off the truck's bed at the lot's stop, the wrong part refused out loud. The last part frames it, paid for and thanked for by the one who speaks for it, and it stands the next morning. The first is June's stage by the pond, with a show night every seventh day: the townsfolk at the stage at dusk and its lanterns lit. M18b built: the truck turns off the street down the lane to two stops, and Rosa's two homes go up either side of it, one after the other; the morning after each stands, a new neighbour moves in, Nell and then Teo, out about the town by day with asks of their own, home at dusk with their windows lit. M18c built: Hank's nursery by the pond, from 4 m pine and maple and Otto's oak quarters, whose door, once it stands, sells the acorns and maple saplings in the farm's place, its bed of seedlings showing the week's shelf. M18d built: Mabel and Otto's church at the lane's end, from pine, maple, the workshop's benches and two oak beams (or 6 m maple without the saw shed), the town paying for its bell with the last part; the morning it stands, Mabel and Otto renew their vows before its door with the whole town in its yard, and its bell rings at dawn and dusk. **Decided** (D99): every lot's sign is read with `a` in the zone before it, until it stands: what the lot is kept for, who wants it and that the notice board has it once posted, what is still to bring once taken, and that it stands by morning once framed.

## The workshop

**Decided** (D53): a lean-to on the warehouse's west wall, bought in the warehouse's shop for $500. Once owned, the warehouse's menu has a Make tab, a row for each good, each made from a few pieces of stock of one species and set lengths, mostly the short offcuts orders never ask for. Holding `a` on a row works the good a stroke of the best cutting tool at a time, so a better saw makes it faster; let go, the work waits, and another row or tab loses it. A made good goes onto the warehouse's shelf, 12 at most (D59; once into the logger's pack of 6), taken to town in the arms or on the truck, and the general store there, a fourth shopfront, buys each at its pay. **Decided** (D98): it buys only 5 of each kind of good a week, each kind's week begun by its first sale and over 7 mornings later, charcoal and beams without end; the goods pay a fifth more for it. It stands at the west end of the shop street, beside the square, past the farm, the hardware store and the garage, so a trip to sell walks the town.

**Decided** (D69): the lean-to stands beside the warehouse, against its west wall, its front in line with the warehouse's: 4 cells wide and 2 deep, solid once bought, and refused while something is on its spot. The workshop has its own menu, opened with `a` in a zone outlined in front of its bench as the warehouse's is at the door, of two tabs: Make, which leaves the warehouse's menu, and Shop, which sells the offcut rack for $150. The rack stands under the lean-to's roof and holds 12 pieces of 1.5 m or less, shorter than any order asks for, besides the woodpile's capacity: a short piece put into stock goes in the rack while it has room and on the woodpile after, and orders, Make and scrap draw on both as one stock. **Built**, for the designer to judge: the lean-to's look, the rack's size and price.

- Pine goods: a birdhouse (0.5 m), $25; a stool (1 m and 0.5 m), $45; fence posts (two of 1.5 m), $75; a bench (two of 2 m), $100. Maple goods, once maple has reached stock: a chair (two of 1 m), $200; a table (two of 2 m and one of 1 m), $500. **Decided** (D53, D62): a good pays about two and a half times what its wood would as an order, so a trip to town beats the board at the door; the asks pay half again the store's price. The work is *Chosen for the designer to judge*.
- **Decorating the homestead.** **Decided** (D70): every good can be set down at home. Carrying an armful, `b` sets one down on the cells ahead where a ghost shows, on grass, dirt or gravel, never on what must stay clear (the drop zone, the barn's lot, the lean-to and the zone at its bench, the rail station, where things arrive); it stands there, solid, until `a` held picks it up again. A tap of `a` at a stool, a chair, a bench or a picnic table sits the logger on it, and the animals keep calm while they sit; a bird visits a birdhouse by day and flies off as they come; a lamp post is lit at night. The workshop also makes a lamp post (2 m and 0.5 m), $65, a planter of flowers (two of 1 m), $50, a picnic table (three of 2 m), $150, a signpost (1.5 m and 0.5 m), $50, and a mailbox (1 m and 0.5 m), $45, sold in town as the rest, paid as D62 pays the others. A save keeps every decoration. **Built**, for the designer to judge: where it may and may not go, and the new goods' pays.
- **The garden.** **Decided in shape** (D90): the farm and the hardware store sell paths (gravel, stone, brick), beds of tulips, daisies and bluebells, shrubs, a garden gnome, a bird bath and a fountain, in packs bought again and again, never made at the bench and never sold. Kept in the warehouse apart from the shelf, taken out an armful at a time, set down and lifted as the decorations are; a path is walked on. **Built**, for the designer to judge: the prices and the art.
- **Mowing.** **Decided in shape** (D91): a push mower from the hardware store and a riding mower from the garage, kept by the west road; mown grass shows light and dark stripes the way it was mown and grows back in a week. **Built**, for the designer to judge: the prices, the week, the speed and the art.

## Planting

**Decided** (D31), settling D9 for M9:

- Buy saplings at the warehouse's shop, 5 to a bundle, and plant them on the hidden tree grid, one tree a cell, in the cell ahead of the logger. Each is moved a few pixels and stretched by a hash of its cell, as the map's pines are, so a planting reads as a forest, not rows.
- Only grass takes a sapling. A taken cell is refused when you try, shown by a red ghost outline. A sapling may stand right beside a tree or another sapling, in the next tree cell, as the map's own pines stand (D49). A stump does not take its cell: planting clears it. Nothing is punished later.
- A sapling planted badly comes out with the felling tool: facing it, two chops, each started with a fresh press of `a`, or one press held. It leaves grass, no stump and no wood, and the sapling is not given back. **Decided** (D49)
- Saplings bought go into the hands. The warehouse's Stock tab puts those in hand back into the warehouse, where they offer no planting, and takes them out again. The shop sells a crate of 25 beside the bundle of 5. **Decided** (D73)
- A sapling grows a stage every morning, slept or not: a sprout, a seedling, a sapling, a young pine, and on the 4th morning a full pine to fell. A sapling is solid from the day it is planted.

## Day and night

**Decided** (D29), settling D10 for M8:

- A day is 15 minutes from dawn to dawn: about 10 of day, 1 of dusk, 3 of night and 1 of dawn. The light changes through it. Nothing is lost by staying up.
- Night is dim blue, not black. The logger's lantern lights itself at dusk, about 6 cells round them, and the warehouse's windows glow. Nothing is hidden; work goes on.
- Lights never stack past one full light: where the lantern meets a lamp, a window or headlights, the spot is no brighter than one full light. No light gives way to another: under a lamp the lantern adds nothing past the lamp, and the headlights' beam runs through a lamp's pool to its whole reach. **Decided** (D80, D93)
- Sleeping, from a row of the warehouse menu offered from dusk until dawn, skips to the next morning and does the day's bookkeeping: the unfilled order that has waited longest leaves the board and a new one takes its row. You want to sleep for tomorrow's board, not because a bar ran out. Morning comes without sleep too, with no bookkeeping.
- Sleep saves the game: the morning it brings is saved, and the next launch wakes you at home on that morning, with the day, the money, the stock, the board, what you bought, your saplings, the woods as you left them and the log on the sled. Where you stood, the cow's lead and a piece in your arms are not kept. A day you never sleep through is not saved. There are three save slots, picked on the engine's title screen at launch, each with its day and money. **Decided** (D92)
- Esc in the shipped game opens the engine's menu: `Resume`, `Sound` and `Exit`. It has no `Save`: sleep stays the one way to save. **Decided** (D50)

- The truck and the tractor have headlights, built in, not a purchase: from dusk to dawn, a beam about 9 cells ahead of the one the logger drives, the way it faces, at home or in town. At the wheel the lantern is off; on foot it is lit. **Decided** (D80)

**Decided** (D79): the cabin.

- A cabin stands on the far bank at the end of the logging road's spur, a ruin from the start, never bought. Logs brought into the zone before it fix it up: by default 2 of 4 m, 3 of 2.5 m and 3 of 1.5 m, of any wood, by hand, on the sled, the truck, the trailer or in the grapple, and only those it still needs. The last makes it whole at once.
- Whole, it is a second bed: `a` at its door from dusk to dawn sleeps as the warehouse's Sleep row does, and a save wakes the logger at the bed last slept in. It stores no logs: the train and the river bring far logs home.

**Decided** (D86): charcoal.

- An old stone kiln stands in ruins west of the cabin, never bought, working once the cabin is whole. A kiln takes a fuel log of at least 2 m and a charge of 4 m in pieces of 1 m or less, any wood, counted in meters, by every way the cabin takes logs; the wrong piece is refused. Full, it lights at once, smokes, and by the next morning, slept or not, holds 2 bags of charcoal. The first firing relights the ruin.
- The bags wait beside the kiln; `a` with empty hands takes an armful of 2. They go to town in the arms or on the truck and sell at the general store for $20 each, half again on market day, or go back on the warehouse's shelf. They are not set down on the homestead.
- Once the old kiln has fired, the warehouse's shop sells a big kiln for $1,500, standing at once on the grass south of the yard: a 4 m fuel log and 30 m of short wood make 12 bags. `a` in its zone with empty hands loads it from stock.

## Seasons

**Decided** (D96), from the draft `seasons-draft.md` at the designer's "lets add the seasons", M19a with fall's weather and the logger's clothes:

- The year turns through winter, spring, summer and fall, 7 days each, a 28-day year. **A new game starts on the first day of winter.** The season comes from the day's count, so a save keeps nothing new. The menu's title reads "Winter 3" (and "Winter 3 dusk"), the map screen "Winter, 4 days left", and each season's first morning brings a notice in the tips' band.
- **Winter.** The ground is too hard to plant: `a` with saplings is refused with "ground too hard to plant", and the seed planter makes no row. Nothing planted grows: saplings, young maples and acorns rest through winter's mornings and grow again in spring. Mown grass stays mown. The cow's sled slides on the snow, so leading it loaded is the walk's pace. Snow on the ground and on the pines' tiers, the maples bare, and snow falling on about half its days, the first always.
- **Spring.** Fresher grass and maples; everything grows again.
- **Summer.** The art as drawn. Mown grass grows back in 4 mornings instead of 7.
- **Fall.** Light rain, every fall day by default, under a grey day's light; puddles on the dirt and the grass; the dirt darker with wet; the maples red and gold. On foot on wet ground, grass, dirt and the ford, the logger walks at 2 pixels in 3 steps, about 70% of the walk (the nearest even beat to it), and a heavy load at 1 in 3. The roads, the paving and the decks stay quick. The vehicles and the cow are not slowed.
- **The logger dresses for each:** a red toque, a navy coat and grey wool trousers in winter; green flannel and a brown cap in spring; the yellow cap, red flannel and jeans of summer; a yellow rain slicker and hat in fall. Not chosen by the player.
- *Not yet* (the draft's M19b and M19d, *Proposed*): in-season prices and mud for the truck in spring, the harvest fair, the townsfolk's seasonal lines, bare maples drawn by hand, and the birds by season.

**Decided** (D97): the train runs on charcoal.

- The station has a coal bin by its depot, holding 6 bags, shown as bags in a row in its zone. Each bag runs 10 trains: a train that takes logs off the car burns one.
- **With the bin empty, no train stops for the car at all,** and the logs wait on it. A first-time tip says so. The passing trains are otherwise unchanged.
- Charcoal goes in from the arms, `a` in the station's zone, or off the truck's bed as it unloads there; a full bin is refused, the rest kept. A new station comes with one bag in its bin, and so does a station in a save from before the bin. The bin is kept in a save.

## Wildlife

**Decided** (D36): deer, rabbits, foxes and small birds wander the grass on their own, to make the woods feel alive. They are flavor, not a task: they never block anything, and no save keeps them. On the wider map there are as many to a screen as the homestead had, some 200 in all. *Chosen for M11a* (D42)

- They graze, wander a little, and graze again, on grass, and cross the dirt and gravel of the roads, the trails and the yard to the next grass, never the pond, the river or the rail line, and walk round the trees, never into them; they appear only on grass. **Decided** (D63)
- They are shy: the logger coming near, a blow of a tool or a tree's crash nearby, or a passing train startles them, and they bolt away and calm down; a bird flies off in an arc and lands further on.
- Fewer at night: deer lie down, and birds leave at dusk and come back after dawn.
- Heard from where they are (D37, D38), quieter the farther and to their side: a bird's alarm as it takes off, robins singing now and then by day, a fox's bark at dusk and at night, and an owl far off at night. Deer and rabbits are silent.

## Look

- Lit from the top left. Buildings, trees, stumps, lying trunks and the logger cast shadows on the ground, down and right, each a shade darker along the ground's colors. **Decided** (D20)
- The woods look grown, not planted: each species stands in four shapes, one tree in four a shade lighter, besides the flip, nudge and stretch every tree has from its cell. **Decided** (D51)
- Water moves: glints of light come and go on open water, drifting ~~east~~ west (D77) with the river's current and still on a pond, never over the bank. **Decided** (D51)
- The river runs: low swells come up on its open water, ride ~~east~~ west (D77) a few cells and rise and fall a pixel as a wave passes down the river, and small splashes break against the ford's stones, the bridge and the trestle, thrown back upstream, on their east faces since the river runs west. The pond has neither. **Decided** (D65)
- Wheels turn: the truck's, its small trailer's, the tractor's and the log trailer's bunks' turn as they roll, at the speed they roll and the way they go, and stand still with them. A log afloat slides under the bridge and the trestle a column at a time, never over their decks. **Decided** (D82)
- Some days are breezy: about one in two, the first day always. On them gusts run west over the woods, the way the train's smoke drifts, and as one passes a tree the top of its crown leans a pixel west for a moment, its trunk staying put, so the woods barely sway in a ripple; now and then a gust takes a leaf or a needle off a crown and carries it west as it falls; and short streaks of air run west over everything. A calm day has none of it. Nothing of it is kept or changes play. **Decided** (D71)

## Sound

- Short sound effects, one for each thing that happens, made by the engine's synthesizer from `assets/sounds.toml`, each of layers that sound like the thing (D32), and those that happen over and over a little different each time: the axe's chop and its bite at a cut mark, a tree's crash, a trunk's crack in two, a lift, a thud put down or onto the sled, a knock into stock, a coin for an order and a small one for scrap, a flourish for a purchase, a moo when the cow's lead is taken (one of three recordings of a cow, picked as if at random, D35), the animals' calls (recordings, D37), the crossing's bell as its lamps change, a whistle when the train is held, and soft tones for sleep and morning. Every refusal makes the same two dull notes, falling. No music yet, and no sound of walking. **Decided** (D30)

- Sounds away from the logger are heard from where they are, quieter the farther and to their side, and not at all a screen past the edge: the animals' calls, the crossing's bell and the train's whistle. What the logger does is heard in the middle. **Decided** (D38)

## Controls

*Proposed*: buttons only, no mouse.

- Arrows or WASD: walk, or steer a vehicle. On foot you walk in eight directions, a pixel a step on each axis, so a diagonal is the faster way. **Decided** (D21)
- `a`: use. Chop, cut, pick up, drop off, get in, open the warehouse menu.
- `b`: back. Leave a menu, put down what you carry, get out.
- `start`: the map screen, which stops the world while it is open. **Decided** (D52)
- **A gamepad.** **Decided** (D84): on the desktop a pad is the same controller through the engine (its A146): d-pad or left stick, bottom face button `a`, right one `b`, Start `start`, Back the player's menu. Shift, the tractor's rear key (D64) and the planter's row (D73), has no pad button yet, which is Open.
- **Hints.** A bar along the bottom of the screen names what the keys do right now, by the keyboard's keys, Z, X and the arrows, or by a pad's, A, B and Start, whichever was pressed last (D94), such as "Z chop", "Z cut  hold Z lift", "Z deliver 3/12  X put down", "Z warehouse", "Z lead cow", "hold Z load sled" or "X let go", and in the menu "Z fill  ^v pick  <> tab  X close", and says why when nothing can be done ("blocked: fell another way", "too heavy to lift", "need 2 more", "short $380"). It shows whenever there is something to do. **Decided** (D25)
- **The first day's lesson.** A new game asks for one thing at a time in the tips' band, with an arrow over where to go: fell a pine, cut the trunk, lift a piece, carry it to the warehouse door, fill an order. Each step is done when the world shows it, so doing a step early skips the ones before, and the lesson, kept in the save slot, never shows again once the first money comes. `[hud] lessons` turns it off. **Decided** (D95)

## The book

**Decided** (D101): a book of every kind of animal watched and every fish caught, two pages beside the map on the map screen. It is a reason to sit on the bench that was built, not a task with a reward.

- An animal is found by watching it, calm and in view for 2 seconds, from a seat, while fishing, or through the binoculars; at night it must stand in a light. The owl is found by its hoot. Walking past finds nothing.
- Fishing is catch and release: a rod, `a` to cast facing water, `a` again on the bite, a card with the fish and its length, and it goes back. What bites depends on the water, the season, the hour and the rain. Nothing is kept or sold.
- A bird feeder, a salt lick and a corn trough from the farm are set down as decorations and never run out. Each brings animals that come for nothing else: cardinals, turkeys by day, raccoons after dusk, the white stag at first light.
- Squirrels, ducks, herons, bears and moose live in their own parts of the map; ducks, herons and bears are away in winter. The moose, the bear and the stag are wary and bolt from far off, from a seated logger too.
- Each season has an animal of its own, seen in no other: the snow hare in winter, the fawn in spring, the turtle at the water's edge in summer, the goose on the water in fall.
- Binoculars, held up with `b` at home, swing the view far ahead so a wary animal can be watched from where it does not mind.

## Never

- A physics engine, or anything that tumbles, snags or wedges. (D2)
- Stumps, debris or offcuts that block travel. (D8)
- Workers or vehicles that work without you. (D3)
- Stamina, hunger, upkeep timers, or a failure state for being far from home. *Proposed* (D10, D12)
- Growth that quietly stalls because of a choice the player could not see. **Decided** (D31)

## Open questions

1. Answered (D39): the truck carries bucked pieces only, and the cow drags whole logs; a log lifter may come late.
2. What is the end goal? For example, one large contract filled over the whole game, or something on the map restored with your timber. A candidate (D45, *Proposed*): the town off the west edge, restored through its people's contracts.
3. Answered (D56): the tractor's processor head cuts to length at the mark you slide, near-instantly; the felling head only fells.
4. Answered (D27): you lead the cow on foot, and it follows your trail.
5. Answered (D40): the map is about 300×220 cells, 7.5 screens across and about 10 down. (A meter of trunk is 4 px: D19.)
6. Answered (D31): a tree's grid cell is 16 px, two map cells, as M1 built it, and planting (M9) is built on it.
7. Answered (D30): sound effects for what happens; music is still open.
8. Answered (D28): bells, then the track is closed, and the train waits for anyone already on it.
9. How is the truck kept from getting stuck among trees off the road? Candidates are in D39. Built, for the designer to judge (D41): a box long the way it faces, turned only where it fits, so it can always go back the way it came.
10. The town (D45, *Proposed*): whether an order pays when it is filled or when the buyer's truck leaves; whether the cow and the truck later cross to town with you. Answered for the first slice (D46): only the logger crosses, on foot; a save does not keep the town, since sleep is at the warehouse; and the engine holds two maps, as two `map` blocks in one file. **Decided** (D59): the truck crosses, driving itself between stops in town; the cow and the tractor stay home.
