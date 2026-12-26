# Icon key

Read the frame and context as well as the picture. These descriptions identify symbols without reproducing artwork. See the [action key](data/actions.json) for stable action IDs and the [action procedure](topics/action-resolution.md) for timing. [Book p. 24]

The [visual guide](visual-guide.md) connects these descriptions to private page images and crops when built.

## Action cards

**Blue diamond.** Skills and Curses form the Action Deck. Shared life force. The Discard Pile holds the same card family. [Book pp. 6, 24](topics/setup-and-limits.md) · `icon.action-deck`

## Adventure cards

**Green or gold diamond.** Numbered cards in the Adventure Deck. Green precedes gold for the same number. A terrain number in play does not summon a card. [Book pp. 4, 14, 24](topics/consequences.md) · `icon.adventure-deck`

## Exploration cards

**Grey diamond.** Cards that hide unexplored spaces. Resolve before replacing the space. A numbox directly calls an Adventure card. [Book pp. 6, 18, 24](topics/exploration-and-movement.md) · `icon.exploration-deck`

## Curse

**Skull.** Worth zero successes. A discard-origin Curse with empty deck ends play. A Curse drawn from the deck is harmless. [Book pp. 6, 17, 24](topics/states-and-life-force.md) · `icon.curse`

## Skill

**Blue hand.** A positive Action card. At most one revealed Skill may be kept per action. Character-specific Skills go only to their owner. [Book pp. 6, 12, 24](topics/action-resolution.md) · `icon.skill`

## State or Character

**Orange hand.** A harmful State or the character card. States are outside the separate Skill and Bonus limits. The acquisition loss symbol has a separate effect. [Book pp. 5, 7, 16, 24](topics/states-and-life-force.md) · `icon.state`

## Bonus

**Green hand.** A positive card held in hand. Counts toward the Bonus limit, separately from blue Skills. [Book pp. 5, 12, 15, 24](topics/setup-and-limits.md) · `icon.bonus`

## Item

**Black die.** A card in an inventory with durability shown by a die. Several cards can form one item. Quest items go under the shared card. [Book pp. 5, 15, 20, 24](topics/items-and-crafting.md) · `icon.item`

## Quest item

**Brown book.** Stored under the Satchel & Journal. Shared and readable at any time. It does not use an inventory die. [Book pp. 5, 7, 15, 24](topics/setup-and-limits.md) · `icon.quest`

## Temporary event

**Hourglass.** Resolve immediately and discard unless instructed otherwise. A mandatory action waits for the current action to finish. A Permanent event stays attached. [Book pp. 4, 15, 24](topics/consequences.md) · `icon.temporary`

## Permanent event

**Curved placement arrow.** Place aligned with its arrow toward the attached terrain. Its effects and actions are available on that terrain. An action pictured in the arrow has already been performed. A plain curve alone does not identify an action. [Book pp. 4, 6, 15, 24](topics/consequences.md) · `icon.permanent`

## Purchasing cost

**Grey ornate X.** Spend the indicated experience to purchase an Advanced Skill when permitted. Only when the game offers a purchase. A blue X+ is an action cost. [Book pp. 6, 23, 24](topics/setup-and-limits.md) · `icon.purchase`

## Available action

**White square.** An action may be chosen if its prerequisites are met. Resolve one action at a time. A brown square marks a matching effect. [Book pp. 10, 11, 24](topics/action-resolution.md) · `icon.available`

## Performed action

**White square in a placement arrow.** This action cannot be repeated from the attached terrain while the event remains. The arrow points toward the terrain. A free white square offers an action. [Book pp. 10, 15, 24](topics/setup-and-limits.md) · `icon.performed`

## Mandatory action

**White square with red jagged frame.** Take immediately after the current action, or on arrival where applicable. The involved group takes it collectively and no others may join. A temporary-event follow-up keeps that group. A lock restricts cost changes. It does not mean mandatory. [Book pp. 10, 15, 19, 24](topics/action-resolution.md) · `icon.mandatory`

## Matching effect

**Brown square.** Apply eligible effects during a matching action as printed. For an inventory item, use it and lower durability once. A white square offers an action. [Book pp. 11, 12, 21, 24](topics/action-resolution.md) · `icon.matching-effect`

## Locked cost

**Red padlock.** Do not alter default cost by group trade or extra draws. Effects from cards in hand or inventory may reduce cost. The all-character symbol controls participation. [Book pp. 11, 24](topics/action-resolution.md) · `icon.lock`

## All characters

**Red staircase.** Every character in the game must participate. A consequence may reset the board elsewhere. A red mandatory frame controls timing and restricts participation to the currently involved group. [Book pp. 10, 11, 24](topics/action-resolution.md) · `icon.all-character`


## Terrain restriction

**Red barred circle.** On this terrain the indicated fire, craft and rest actions are forbidden. Applies while on the terrain. Missing resources alone do not prohibit crafting. [Book p. 24](topics/items-and-crafting.md) · `icon.terrain-prohibition`

## Default cost

**Blue diamond X+.** Minimum default number of Action cards. Effects and permitted trades can change the final cost. A gold star gives difficulty. [Book pp. 11, 24](topics/action-resolution.md) · `icon.cost`

## Cost reduction

**Blue diamond with minus X.** Subtract the indicated cards during Cost. Final cost cannot be negative. A lock still allows card effects. [Book pp. 11, 24](topics/action-resolution.md) · `icon.cost-reduction`

## Difficulty

**Gold star with X.** Minimum successes needed for success. A group trade can raise it. An individual full star is a success. [Book pp. 11, 24](topics/action-resolution.md) · `icon.difficulty`

## Success

**Full gold star.** Add one success during Result. Pair complementary half-stars only on equally oriented cards. A lucky 7 alone gives no success. [Book pp. 12, 24](topics/action-resolution.md) · `icon.success`

## Half star

**Left or right half of a gold star.** Pair complementary halves to make a full star. Cards must face the same way. A half alone is not a full success. [Book pp. 12, 13](topics/action-resolution.md) · `icon.half-star`

## Lucky 7

**Dark stylized 7.** An effect may grant a success per revealed 7. Only revealed left-strip icons count. Without a matching effect a 7 adds zero. [Book pp. 12, 13, 24](topics/action-resolution.md) · `icon.lucky-seven`

## Success per lucky 7

**Gold star over stylized 7.** Add one success per revealed lucky 7 during Result. Use an eligible item or Skill effect. It is worth zero with no revealed 7. [Book pp. 12, 24](topics/action-resolution.md) · `icon.success-per-seven`

## Success consequence

**White panel.** Apply this consequence on success. Meet or exceed difficulty. Dark panel is failure. [Book pp. 11, 12, 24](topics/action-resolution.md) · `icon.success-panel`

## Failure consequence

**Dark panel.** Apply this consequence on failure. No failure panel means no panel consequence. When more than one character participated in a failed action, the active player must take card 100 after the consequence, even with no panel. This general penalty does not apply to solo actions. [Book pp. 11, 12, 24](topics/action-resolution.md) · `icon.failure-panel`

## Numbox

**Dark-green numbered box.** Take the matching Adventure card, green first. Restore the Past if no matching card is available. A number printed on terrain identifies it. [Book pp. 14, 24](topics/consequences.md) · `icon.numbox`

## Explore and replace

**Grey diamond arrow to green.** After resolving Exploration, replace the open space with its Adventure card. A Permanent event can block the space. Placing terrain does not move figures. [Book pp. 18, 24](topics/exploration-and-movement.md) · `icon.explore-replace`

## Banish and replace

**Green diamond arrow to gold.** Banish the green card and immediately replace it with gold of the same number. Store the banished card separately. Ordinary discard goes to the Past. [Book pp. 17, 24](topics/consequences.md) · `icon.banish-replace`

## Move consequence

**Black four-way arrow.** Move all involved figures to one reachable terrain. An uninterrupted chain is required. Intervening events can block it. Not an exploration command or a numbox. [Book pp. 19, 24](topics/exploration-and-movement.md) · `icon.move-consequence`

## Number banner

**Blue or purple flag with pictograph and value.** Take the base number or add the banner value when an involved character uses an item or qualifying Quest item with the matching pictograph and value. Colour alone is insufficient. [Book pp. 14, 21, 24](topics/consequences.md) · `icon.banner`

## Durability loss

**Minus and black X die.** Affected players distribute the indicated pip loss across items unless told otherwise. Discard an item when its die reaches zero. Using an item normally costs one pip. [Book pp. 17, 24](topics/items-and-crafting.md) · `icon.durability-loss`

## State life-force loss

**Crossed cards beside orange hand.** Discard one Action card per Character and State already held before acquiring this State. Prevention avoids the loss. Replacement follows payment. A Curse revealed from the empty-deck discard ends play. [Book pp. 16, 24](topics/states-and-life-force.md) · `icon.state-loss`

## Hidden-number back link

**Number with question marks or back-link marker.** Check the taken card’s reverse for the number of the card that revealed it. Return the wrong card if the link is absent. A numbox is a direct instruction. [Book pp. 16, 19](topics/exploration-and-movement.md) · `icon.hidden-link`

## Action pictures

These labels describe the pictures and, where given, the names used in the book’s examples. The white square offers the action. The same picture in a brown square identifies an effect that matches that action. The action’s actual card supplies its cost, difficulty and consequences. [Book pp. 3, 11, 18–21, 24](topics/action-resolution.md)

| Picture | Name or context | Route |
|---|---|---|
| Sword | Fight, also combat | [Action resolution](topics/action-resolution.md) |
| Shovel | Dig, also digging | [Action resolution](topics/action-resolution.md) |
| Pathfinding sign | Pathfind, to open an Exploration space | [Exploration](topics/exploration-and-movement.md) |
| Climbing figure | Action pictured on a Permanent event, pp. 4 and 10 | [Action resolution](topics/action-resolution.md) |
| Open hand | Action pictured on a Quest item, pp. 5 and 10 | [Action resolution](topics/action-resolution.md) |
| Folded map | Upper-right action on the terrain example, p. 4 | [Action resolution](topics/action-resolution.md) |
| Walking figure | Move, on connected terrain | [Movement](topics/exploration-and-movement.md) |
| Anchor | Swim or sail in the banner example | [Consequences](topics/consequences.md) |
| Snowshoes | Movement picture shown alongside walking and the anchor | [Movement](topics/exploration-and-movement.md) |
| Head profile | Action pictured on a Skill in hand, p. 10 | [Action resolution](topics/action-resolution.md) |
| Magnifying glass | Brown matching effect pictured on the item, p. 5 | [Action resolution](topics/action-resolution.md) |
| Letter-like marks | Brown matching effect pictured on the item, p. 5. Cuneiform and decipher are informal search hints. | [Action resolution](topics/action-resolution.md) |
| Music notes | Brown matching effect on the left item example, p. 9 | [Action resolution](topics/action-resolution.md) |
| Key | Brown matching effect on the item example, p. 13 | [Action resolution](topics/action-resolution.md) |
| Target rings | Brown matching effect on the combined item, p. 20 | [Action resolution](topics/action-resolution.md) |
| Angled rod | Brown matching effect on the Bonus and combined item, pp. 5 and 20 | [Action resolution](topics/action-resolution.md) |
| Plus cross | Brown matching effect on the Skill example, p. 6 | [Action resolution](topics/action-resolution.md) |
| Crossed utensils | White action square on the item example, p. 10. Eat and cutlery are informal search hints. | [Action resolution](topics/action-resolution.md) |
| Crafting tool | Craft a Skill into an item | [Crafting](topics/items-and-crafting.md) |
| Flame | Make fire | [Items](topics/items-and-crafting.md) |
| Hammock | Rest, restricted on marked terrain | [Terrain restrictions](topics/items-and-crafting.md) |

A brown-only picture identifies an effect match in the example. Look for its white action square on the actual card. The hammock appears on the State example as well as in the terrain restriction. The snowshoe description identifies the pictured symbol on p. 19. Consult the actual card for the action’s name and effects. The book’s illustrations do not establish the contents of unseen cards. See the [action IDs](data/actions.json).
