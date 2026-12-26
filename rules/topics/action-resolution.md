# Action resolution

## Read the action

The white square names the action, the blue X+ gives its default card cost and the gold star gives the successes required. Read the white success panel and dark failure panel. An absent failure panel means no panel consequence. The general penalty for a failed action involving more than one character still applies. Unless the text says otherwise, the consequence applies to the active player. The all-character symbol requires everyone in the game to join. See the [icon key](../icons.md) for the red staircase and other action symbols. [Book pp. 10–11, 24]

## Resolve in order

1. **Item.** Each involved player may use items in their own inventory. Lower each chosen item’s die by one, once per item for this action, however many cards form it. Choose which matching brown-square effects to apply, at most once per used item during the action. Remove a die reaching zero. The selected matching effects still apply in Cost or Result. Discard that item’s cards at the Discard step. [Book pp. 11–12]
2. **Cost.** Start with the blue X+. If several players participate, they may trade one fewer card for one extra required success per card. A locked action forbids that trade and extra draws. Effects from involved players’ hands and used items can still reduce locked cost. For unlocked actions, attached Permanent events and Quest items can also reduce cost. Floor the cost at zero. The active player draws the final cost face down, then may draw extra cards if unlocked, before revealing. Track the origin of each card if the deck runs out. [Book pp. 11, 17–18]
3. **Result.** Reveal the drawn cards. Count full gold stars and pair complementary half-stars on cards facing the same way. Apply relevant effects from hand, used items, attached events and Quest items. A lucky 7 counts only through a matching effect, once per revealed symbol. Left-strip stars and lucky 7s count only when revealed in this step. Compare total successes with difficulty. A Curse from the Discard Pile while the deck is empty ends play immediately. [Book pp. 12–13]
4. **Skill.** The active player may give at most one revealed Skill to one involved player, including themselves. A character-specific Skill can go only to its matching character. Temporary hand excess is allowed. A Curse cannot be kept. [Book pp. 12, 22]
5. **Discard.** Put other drawn Action cards in the Discard Pile. Discard cards of items whose dice reached zero to their proper destinations. When the deck is empty, shuffle discarded Action cards back into the face-down pile. [Book pp. 12, 17]
6. **Consequence.** Apply the matching panel. If an action involving more than one character failed, the active player must take card 100 after the consequence, even when no failure panel is printed. Resolve the State through the normal acquisition rules. This general penalty does not apply to a solo action. Finish the current action before taking a mandatory follow-up with the required group. [Book pp. 12, 15–16, 22]
7. **Hand limit.** Each involved player discards chosen excess Skills and Bonuses against their separate limits. States and Characters are outside both limits. [Book pp. 7, 12]

## Printed chances

The [odds data](../data/odds.json) records the printed table on p. 13. For three cards and two successes the printed value is 75%. An empty printed cell remains unknown here. The table uses the initial common and character Skills, excludes lucky-7 effects and Advanced Skills, and is constant across player counts. It does not calculate the odds of the current deck. See [life force](states-and-life-force.md).

Use `seventh odds --cards 0..7 --stars 6` to compare printed columns.
Blank cells and positions outside the chart have no printed percentage.
Six is the last printed column, not a draw limit. Choose the cost before
revealing cards. After revealing, use `seventh tally --whole 3 --left 4 --right 2`
to count five base successes and two spare left halves. Pair
opposite halves on cards facing the same way. A lucky 7 adds successes only
with a matching effect. If an effect is unresolved, the known count is
provisional. Check the physical action for its required successes and any
effects. [Book pp. 11–13, 17–18]

For a supplied joint profile, the [modelled draw guide](../../docs/seventh.md#modelled-draw-odds)
explains exact odds without replacement. Choose the draw before revealing.
Drawing past the Action Deck reaches the Discard Pile, where a Curse can
end play. No odds for that mixed draw are supplied. [Book pp. 11–13, 17–18]
