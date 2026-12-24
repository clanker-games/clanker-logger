# The ending (M16 draft)

A draft for the designer to mark up, from "Draft ending and add music" (2026-12-24). Nothing here is built. Every part is *Proposed* until the designer says otherwise, and the four choices below each carry the default a build would take. It answers Open question 2 in `design.md`.

## The ending in short

**The game ends on the morning the church stands.** The whole town is in the churchyard, Mabel and Otto say their vows again after forty years, and Rosa tells the logger that the town needed them. Two short pages follow, what you built and the credits, and then you are back in the yard with the day still going.

It fits because the town was quiet when the logger came, and every board of the church is theirs. It is an arrival, not a stop: no score, no failure, nothing locked afterwards (pillar 2).

## Four choices for the designer

Each with the default a build would take.

1. **Is the church morning the ending?** Default yes. Rosa's first market day would come sooner and ask for less. Every ask and building done would be fuller, but some players would never reach it.
2. **Does the church wait for Rosa's market?** Default yes, so the square is alive when the vows come. Without it the ending can come sooner, to a quieter town.
3. **Credits, and in what name?** Default one page, "A game by Matthew Holmes", the name on the commits.
4. **Are these the right words?** Default as written. The ten lines are the part most worth changing by hand.

## What stands in the way today

Read from `main` at c6e88bf (v0.21).

- **You can miss it for good.** The vows are held only on the first morning the church stands, until 130 seconds in (`projects::vows_day`, `CHURCH_UNTIL`). Mabel says "It stands by morning", but nothing tells you to come. Fill the morning's orders first and it is over.
- **You can't see it.** Two of the town's pines stand right in front of the church door, two rows below Mabel's and Otto's places and in the same columns. In the art pass's picture of that morning (start `church_built`) both of them are almost wholly hidden.
- **It can come too soon.** The church is posted once both homes stand and maple is known (`projects::posted`). None of the townsfolk's 20 asks has to be done, so the vows can come before Rosa's market is back.
- **Nothing says it is the end.** Afterwards the notice board reads "Nothing posted yet.", the same words as on the first day.

## What you are working toward

1. **From the first day: a Town page.** A fourth page beside Map, Animals and Fish on the Enter screen. It lists what the town has lost and may get back: the stage, two homes, the market, the nursery and the church. Each is dim until it stands, then shows the day it did. Under them, the asks done, "14 of 20".
2. **The church comes last.** It is posted once Rosa's market is back as well as the homes. The nursery stays optional, since it needs the giant oaks.
3. **The evening before.** As the last part goes in, Mabel says: "All of it, and the bell paid for! Come by in the morning, dear."
4. **That morning.** A line above the hint bar: "The church stands: they wait for you".

## The morning

**It waits for you.** Every morning is the vows morning until you have been. The town stands in the yard from early morning until noon (5 minutes of play), goes about its day, and gathers again the next morning.

**You start it.** Mabel and Otto are at the door, the others in the yard, and one place is left open. In the yard the hint bar says "Z take your place". The logger steps into the open place, the clock holds, and the bell rings three times. Then ten short boxes, `a` for the next, `b` to skip:

- **Mabel:** "Stand with us, dear. We kept you a place by the door."
- **Otto:** "Thirty years of trains. Never late. Not late today."
- **Mabel:** "You were late to the first one, Otto. I waited. I'd wait again."
- **Otto:** "I'd say yes again. That's the speech. That's all of it."
- **June:** "The children want to cheer. Can they cheer? They're cheering!"
- **Hank:** "Good church. Good beams. That's all I'm saying."
- **Nell:** "Breakfast at mine, after. The whole town. Mind the hens."
- **Teo:** "I looked for a bad joint all morning. There isn't one."
- **Mabel:** "You'll stay a while, dear? There's no hurry. There never was."
- **Rosa:** "I said this town needed timber, child. It needed you."

Rosa has the last word because of a line she can say from the first day: "The town needs timber to grow again. Maybe you're the one."

**Then two pages**, on black, `a` to move on:

1. **What you built.** The day and season, the buildings standing, the asks done, and the animals and fish in your book. Every number is already in the save, so old games show true ones.
2. **Credits.** "Logger. A game by Matthew Holmes." Made on Clanker Engine. Animal recordings by Joseph Sardin (BigSoundBank) and the National Park Service. The music, if any of it needs a credit. Last line: "The woods are still there. So is the town."

If the music task makes a tune that suits, it starts with the bell and plays under the credits. The scene works without one.

## Afterwards

- The picture fades back to the yard at the same minute of the same morning. Orders, seasons, planting, the book and the garden go on as they were.
- The church keeps its weekly morning, as now.
- Rosa's old line changes for good: "The town needed timber, child. It needed you more."
- With every ask and building done, the notice board reads "Nothing to ask. Only thank you."
- The scene plays once a game. It is kept at the next sleep, as everything is, so quitting before then only means the town waits again.

## Saves already under way

- **The church stands:** the town holds the morning the next time that game is loaded, and the ending plays as above, even if those vows were seen before.
- **The church is taken or framed:** nothing changes, and the ending comes when it stands.
- **The church is on the board, not taken, and the market is not back:** it leaves the board until the market is. This is the one thing an old game loses for a while.
- The save gets one new field, the day of the ending, empty by default. No version bump.

## Milestones

### M16a. The morning waits (the first small piece)

Worth having whatever ending is chosen, since it fixes a scene players can miss and can't see.

- The two pines before the church door go from `town.map`.
- The vows morning comes every day, until noon, until the logger has talked to Mabel or Otto on it.
- Mabel's new line as the last part goes in, and the line above the hint bar that morning.
- The new save field.

Ends when a test frames the church, stays home two mornings and finds the town in the yard on the third; talks to Mabel and finds an ordinary day the morning after; and loads an old save with the church standing and finds the town waiting. A shot of the morning shows all seven faces.

### M16b. The scene and the credits

The open place, the bell, the ten boxes, the two pages, the fade back, Rosa's new line and the board's.

Ends when a test plays it from "take your place" to walking free again with the clock at the same step, skips it with `b`, and finds it does not play twice after a sleep and a load; every line fits the talk box.

### M16c. The way there

The Town page, and the church posted only after the market.

Ends when a test reads the page on day one and after each building, and the church is posted the day the market is back and not before.
