# How SeeFi talks

SeeFi can find people through a wall, and it will not say that a room is empty. That is the whole character: great powers, and a total inability to exaggerate. Most tools do the reverse.

## Where jokes go, and where they don't

| Place | Tone |
|---|---|
| Cases, README introduction, release introductions | Dry, warm, a bit deadpan |
| Help, buttons, everyday messages | Plain and short |
| Numbers, units, test results, field evidence | Plain, no jokes |
| Errors, warnings, safety, privacy, legal text | Plain, no jokes |

Someone reading an error is already having a bad evening. A study by the [Nielsen Norman Group](https://www.nngroup.com/articles/tone-voice-users/) points the same way: a playful insurance site was rated friendlier, but trusted less.

## Rules

1. **Every joke is true.** The physics is never bent for a laugh. If the fact is wrong, the joke goes.
2. **But, therefore.** Between two scenes there must be a "but" or a "therefore". If it is "and then", cut one. The rule is [Trey Parker's and Matt Stone's](https://speakola.com/arts/matt-stone-trey-parker-nyu-writing-class-2014).
3. **The joke is on the machines, and on us.** Never on someone being watched. No spying jokes.
4. **Say it once.** Short sentences. No exclamation marks, no winking, no memes that expire.
5. **Write it badly today and fix it tomorrow.** Most lines in the first case were replaced at least once.
6. **The lesson survives without the joke.** A reader who doesn't laugh should still learn to read a waterfall.

## The cast

| Who | On the air | In character |
|---|---|---|
| Router | A block 20 MHz wide, in bursts | Overworked. Never thanked. |
| Bluetooth speaker | Hops between 1 MHz channels up to 1,600 times a second, and avoids channels in use | Anxious and very polite |
| Smart bulb | Zigbee: about 2 MHz wide, short and rare | Reports that it is off |
| Microwave | Broad and strong around 2.45 GHz, on for half of each mains cycle | Not sorry |
| Noise | Everywhere | Has no opinions |
| The gap | Time the radio did not listen | The only honest answer in the house |
| SeeFi | Receives only | Knows what it doesn't know |

Sources: [Anritsu on the 2.4 GHz band](https://dl.cdn-anritsu.com/en-us/test-measurement/files/Application-Notes/Application-Note/11410-01137A.pdf) (Bluetooth hopping, and how it avoids Wi-Fi), and [IEEE 802.11-98/240](https://www.ieee802.org/11/Documents/DocumentArchives/1998_docs/82406S-Effects-of-Microwave-Interference-on-IEEE-802.11-WLAN-Reliability.PDF) and [a study of pulsed interference](https://arxiv.org/pdf/1107.5468) (microwave ovens).

## Writing a case

A case is a mystery that can only be solved by reading the picture. It needs a small domestic crime, suspects who are really on the air, one clue per scene, and an answer the player can use at home. The first is in [`case_file.rs`](../crates/seefi-core/src/case_file.rs). A test plays it from start to finish and checks that every suspect is in the picture and big enough to tap.
