# At the table

Start with the card in front of you. Its text overrides the rulebook. These notes explain the shared procedure and point to printed pages. If a card is unfamiliar, read its actual text together. A number on its own tells us nothing about an unseen card’s contents. The players decide what happens. Use the [index](index.md) for a spoken question, the [icon key](icons.md) for a symbol, and the [glossary](glossary.md) for a term.

For a picture of a rule or symbol, use the [visual guide](visual-guide.md). The printed-page references work without a local build.

For a short ruling, use `seventh rules draw`, `seventh rules "hand limit"`
or `seventh rules "permanent event"`. A topic ID opens the broader answer.
See the [query guide](../docs/seventh.md).

## Getting ready

Choose the curses you want to lift and store their Clues under the shared Satchel & Journal. You must lift all chosen curses to win. Each player chooses a Character and takes its figure and a fire figure. Take four dice in solo play, three each with two players, or two each with three or four. Read the introduction and the chosen Clues on both sides. Optional modes direct you to a card before setup. [Book pp. 3, 7, 9, 22](topics/setup-and-limits.md)

For standard setup, shuffle 35 common Skills, five Skills per participating character, four general death Curses and one matching Curse per selected Clue into the shared Action Deck. The Clue stays in the journal. Use `seventh deck` to count the pool or [check categories](../docs/seventh.md#check-the-whole-pool). Start with an empty Discard Pile and empty inventories. Sort the Exploration cards by Roman area and shuffle each area. Sort Adventure cards by number with green before gold for the same number. Do not look at Adventure or Exploration fronts during setup. Take the starting terrain indicated by the Clue, using the lowest number if several were chosen. Put all figures there and place aligned, fog-up Exploration cards in the free adjacent spaces indicated by arrows. Match the terrain’s area. [Book p. 9](topics/setup-and-limits.md)

## Whose turn?

Choose the active player together. The same player may act again. If you cannot agree, the player to the left of the last active player takes the turn. Others on the same terrain may join with the active player’s agreement. Involved players may contribute eligible cards and items. Resolve one action fully before the next turn. [Book p. 10](topics/setup-and-limits.md)

Look for the white action square on the current terrain, an attached event or Exploration card, a newly revealed Temporary event, a hand card, an inventory item or a shared Quest item. Check prerequisites and the red staircase, which requires every character in the game to join. An action shown in an attached event’s placement arrow has already happened on that terrain and cannot be taken again while that event remains. A mandatory action waits for the current action to finish, then happens immediately. A Temporary event keeps the same active player and involved group for its mandatory action. No new players join it. [Book pp. 10–11, 15](topics/action-resolution.md)

## Resolve an action

1. **Item.** Each involved player may use items in their own inventory. Lower each used item’s die by one. A stack is one item. Choose matching effects from its cards, at most once per item for the action. If the die reaches zero, remove it. Its selected matching effects still apply in Cost or Result. Discard those item cards at the Discard step.
2. **Cost.** Start with the blue cost. If several players are involved, they may trade each card of cost for one more required success. A lock prevents that trade and extra draws. Effects from involved hands and used items can reduce locked cost. For unlocked actions, attached events and Quest items can also reduce cost. Stop at zero. The active player draws the final cost face down, then may draw extra cards if unlocked.
3. **Result.** Reveal the cards. Count full stars. Complementary halves combine when the cards face the same way. Apply eligible effects from hands, used items, attached events and Quest items. A lucky 7 adds a success only through a matching effect, for each revealed symbol. Left-strip stars and lucky 7s count only when revealed in this step. Meet or exceed the required successes to succeed.
4. **Skill.** The active player may keep one revealed Skill or give it to another involved player. A character-specific Skill belongs only to its character. A Curse cannot be kept. The hand may temporarily exceed its limit.
5. **Discard.** Put all other drawn Action cards in the Discard Pile. Discard cards of items whose dice reached zero to their proper destinations.
6. **Consequence.** Apply the white success panel or dark failure panel. No failure panel means no panel consequence. Unless stated otherwise, the active player receives the consequence. After a failed action involving more than one character, the active player must take card 100, even if there was no failure panel. This general penalty does not apply to a solo action. Resolve mandatory follow-ups after the current action.
7. **Hand limit.** Each involved player discards chosen excess Skills and Bonuses against their separate limits. States and the Character are separate.

[Book pp. 11–13, 15–17, 22](topics/action-resolution.md)

For the printed chart, use `seventh odds --cards 3..6 --stars 2`.
After revealing, `seventh tally --whole 3 --left 4 --right 2` counts
five successes and two spare left halves. Count lucky 7s only with a
matching effect. [Book pp. 12–13](topics/action-resolution.md#printed-chances)

To compare a known shuffled pile, use
`seventh odds --profile FILE --cards 8..10 --stars 6`. Record joint symbols
before shuffling and update only for known changes. See the
[modelled draw guide](../docs/seventh.md#modelled-draw-odds).

## Does the Curse go in discard?

Yes, if drawn from the Action Deck. It gives zero successes and cannot be kept. When the deck runs out, shuffle the Discard Pile face down and draw randomly from it. A Curse drawn or revealed from that pile while the deck is empty ends the game immediately. If a draw crosses the boundary, remember which cards came from each source. A Curse from the deck remains harmless even if you reveal it after the deck empties. The same danger applies to State-triggered reveals from the pile. Shuffle Action cards discarded while the deck is empty into the face-down pile. An effect returning cards to the deck reforms it and turns the remaining pile face up. [Book pp. 12, 16–18](topics/states-and-life-force.md)

A State with the loss symbol costs one Action card per Character and State already in hand. Pay before adding or replacing the new State. If acquisition is prevented, skip the loss. A duplicate title replaces the old State after the loss. Resolve multiple States in the order named. When several players receive one, the active player goes first and others follow clockwise. [Book p. 16](topics/states-and-life-force.md)

## Numbers, cards and consequences

A numbox summons an Adventure card. Randomly choose green before gold. If only gold is available, check the Past or banished cards for the green one. If no matching card is available, return all Adventure cards in the Past and shuffle its Exploration cards into their deck, then take the newly available card. The active player resolves their card first, followed clockwise by other involved players. A banner may allow adding its number when an involved player uses a matching item or Quest item. For an indirectly found number, check the reverse for the link to the card that enabled it. Return a wrong card. Keep leading zeros. A terrain number identifies a card in play and does not by itself summon another card. [Book pp. 14, 16, 19](topics/consequences.md)

Terrain stays aligned on the board and gets fog-up Exploration cards in free adjacent arrowed spaces. Placing it does not move figures. A Permanent event attaches by its arrow. A Temporary event resolves and goes to the Past unless it says to banish. A Quest item goes under the shared card. Items, Skills and Bonuses can be kept, given to another involved player or discarded. States follow their acquisition rules. Discard blue Action cards to the Discard Pile and Adventure or Exploration cards to the Past. Return means put back in the original deck. Banish means store separately until the game ends. A green-to-gold replacement removes the indicated green card and puts the matching gold one in its place. [Book pp. 14–17](topics/consequences.md)

## Explore or move?

Exploration resolves the fog card first. If it remains as a Permanent event, the space stays occupied. Once clear, take the Adventure card indicated beside the arrow, generally terrain. If it is terrain, fit it to its neighbors and add matching-area fog cards in free arrowed spaces. Resolve any other card by its type. No figure moves automatically. For movement, take the available action at its own cost. All involved figures move to one reachable terrain, connected by an uninterrupted chain of terrain cards. The chain can be long. An event may interrupt it. Take any available mandatory action on arrival. Read card orientation west to east for cardinal directions. If you find a hidden three-digit number, you may replace the card with the matching Adventure card after checking its back link. [Book pp. 18–19](topics/exploration-and-movement.md)

If the table fills, gather all figures on one terrain. Return selected terrain and attached events, keeping the remaining terrain reachable. Recenter the board and fill free arrowed spaces as needed. [Book p. 19](topics/exploration-and-movement.md)

## Items and limits

| Players | Skills per hand | Bonuses per hand | Items per player | Cards per item |
|---|---:|---:|---:|---:|
| 1 | 5 | 4 | 4 | 4 |
| 2 | 3 | 3 | 3 | 3 |
| 3 | 3 | 2 | 2 | 3 |
| 4 | 2 | 2 | 2 | 2 |

A found item can be kept, given to another involved player or discarded. A successful craft turns the Skill into an item. Available resources reduce cost by the printed amounts. Missing resources never prevent crafting. A fire figure supplies fire on its terrain. A new item card can go beneath an existing item within the stack limit. If it shares a keyword with the top card, add its durability to the die, up to six. A mismatch gives no increase. You may relinquish a whole item at any time. Do not dismantle a stack unless a card directs it. [Book pp. 15, 20–21](topics/items-and-crafting.md)

Characters on the same terrain may give or swap whole items. Discard two Action cards for each gift or swap. A received item cannot be combined with another item. Durability loss may be distributed as instructed across affected inventories. A direct loss to zero destroys the item immediately. Discard all its cards and do not assign further loss to it. [Book pp. 17, 21](topics/items-and-crafting.md)

## Pause and resume

A photograph records what you can see. Formal saving requires all figures on one terrain with no action running or mandatory action pending. Discard the board except occupied terrain. From the bottom, group each Character with their hand and item stacks underneath. Put each item’s oriented Save card above all its cards to record durability. Above the character groups place the Discard Pile, Action Deck, shared Satchel & Journal and occupied terrain in that order. On resume, return the Past to its decks, restore terrain, figures and fog cards, then the shared card, decks, hands and items at their saved durability. Return Save cards to the box. [Book p. 21](topics/saving-and-endings.md)

If a player joins, shuffle their character-specific Skills into the Action Deck and enforce everyone’s new limits immediately. Put the new figure with the group. For a temporary departure, save the player’s cards after any agreed item swaps and return their character-specific Skills from the deck and discard. For permanent departure use the elimination procedure. The whole group loses on a Curse revealed from the empty-deck discard, or when an action involving every character in the game has an applicable consequence ending the adventure. If only some characters were involved in that ending, eliminate those characters. See [endings](topics/saving-and-endings.md) for card destinations. [Book p. 22](topics/saving-and-endings.md)

For an unfamiliar picture, try `seventh icon cuneiform`,
`seventh icon eat` or `seventh icon 'gold arrow'`. Informal names can
lead to the pictured frame. An eye or totem remains unverified. Check the
actual square, arrow or banner before applying an effect.
[Icon key](icons.md)
