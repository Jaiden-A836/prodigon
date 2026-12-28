# Gear

Named guns, curses, suit modules, relics, melee weapons and grenades. Defined in
`crates/prodigon-sim/src/gear.rs`, `weapons/kit.rs`, `weapons/gun.rs` and
`burst.rs`. Weapon types and parts are in [weapons](weapons.md). Prices are in
Black Iron.

## Named guns

60 guns have names. A Legendary breaks one rule; the last 20 are Mythical and
break two. They turn up as area rewards at higher danger.

### Powers

| Power | Effect |
|---|---|
| Leeching | Each hit heals 1.5 |
| Kindling | Hits set alight |
| Frostbite | Hits slow for 2 s |
| Concussive | Hits stun 0.35 s (not rulers) |
| Shoving | Hits throw them back |
| Branding | Hits leave them weak for 3 s |
| Arcing | Hits jump to one more within 6 m for 40% |
| Headsman | Double below 30% health |
| Giantslayer | ×1.5 against Anchors and rulers |
| First Blood | ×1.8 against the unhurt |
| Desperate | Up to ×1.8 as your health falls |
| Skyborne | ×1.6 while airborne |
| Outrider | ×1.35 above 6.5 m/s |
| Bursting | Kills deal 35 to up to 6 within 3.5 m |
| Scavenging | Kills give 8 plating |
| Quickening | Kills quicken fire for 3 s |
| Thrifty | Kills ready a grenade |
| Echoing | Every sixth hit does double |
| Bounty | Kills give 2 Black Iron |
| Intimate | ×1.6 within 4 m |

### List

The first twelve have fixed parts:

| Unique | Barrel | Action | Core | Twist |
|---|---|---|---|---|
| Widow's Tax | Crooked | Wind-Up | Burning | Magpie |
| The Long Silence | Long | Pressure | Cold | Long Shot |
| Sunday Roast | Sawn | Alternating | Burning | Slag Wake |
| Old Reliable | Rifled | Kill-Fed | Plain | Executioner |
| Nail Choir | Split | Burst | Bile | Shared Pain |
| Big Mother | Heavy | Weighted | Bile | Crowdbreaker |
| The Barber | Sawn | Quick | Blood | Ricochet |
| Stormwife | Vented | Quick | Shock | Thunderclap |
| Undertaker | Heavy | Weighted | Blood | Gravedigger |
| Baptism | Long | Quick | Cold | Splinter |
| Curfew | Long | Weighted | Shock | Marked |
| Last Psalm | Split | Kill-Fed | Blood | Greed |

The others carry a fixed set of rolled parts and no twist.

| Unique | Type | Grade | Powers |
|---|---|---|---|
| Widow's Tax | Riveter | Legendary | Leeching |
| The Long Silence | Lance | Legendary | Kindling |
| Sunday Roast | Boiler | Legendary | Frostbite |
| Old Reliable | Stub | Legendary | Concussive |
| Nail Choir | Spiker | Legendary | Shoving |
| Big Mother | Slag Mortar | Legendary | Branding |
| The Barber | Ripsaw | Legendary | Arcing |
| Stormwife | Arc Coil | Legendary | Headsman |
| Undertaker | Piston Ram | Legendary | Giantslayer |
| Baptism | Furnace Hose | Legendary | First Blood |
| Curfew | Toll | Legendary | Desperate |
| Last Psalm | Choir | Legendary | Skyborne |
| Glassmouth | Riveter | Legendary | Outrider |
| The Deacon | Boiler | Legendary | Bursting |
| Night Soil | Spiker | Legendary | Scavenging |
| Honest John | Stub | Legendary | Quickening |
| Pale Answer | Lance | Legendary | Thrifty |
| The Aunt | Slag Mortar | Legendary | Echoing |
| Grave Tithe | Harpoon | Legendary | Bounty |
| Cinderella | Furnace Hose | Legendary | Intimate |
| The Magpie King | Lodestone | Legendary | Leeching |
| Second Wife | Limpet | Legendary | Kindling |
| Matins | Toll | Legendary | Frostbite |
| The Congregation | Choir | Legendary | Concussive |
| Sundering | Crucible | Legendary | Shoving |
| Both Barrels | Twinspit | Legendary | Branding |
| Lantern Jack | Flare Pistol | Legendary | Arcing |
| The Magistrate | Coachlock | Legendary | Headsman |
| Fare Dodger | Ticket Punch | Legendary | Giantslayer |
| Harvest Home | Thresher | Legendary | First Blood |
| Tooth Puller | Steam Drill | Legendary | Desperate |
| Bailiff | Doorknocker | Legendary | Skyborne |
| Peacock | Shrapnel Fan | Legendary | Outrider |
| Old Winter | Frost Bellows | Legendary | Bursting |
| Glutton's Gut | Gib Hopper | Legendary | Scavenging |
| The Surveyor | Longnail | Legendary | Quickening |
| Church Mouse | Arbalest | Legendary | Thrifty |
| Stained Glass | Split Prism | Legendary | Echoing |
| Chimney Sweep | Stovepipe | Legendary | Bounty |
| Last Straw | Anvil | Legendary | Intimate |
| Saint Elmo | Arc Coil | Mythical | Leeching, Concussive |
| Millstone | Ripsaw | Mythical | Kindling, Desperate |
| Pile Driver | Piston Ram | Mythical | Frostbite, Echoing |
| Widowmaker | Boiler | Mythical | Concussive, Shoving |
| The Heron | Lance | Mythical | Shoving, Skyborne |
| Dog's Dinner | Riveter | Mythical | Branding, Bounty |
| Prayer Wheel | Thresher | Mythical | Arcing, Branding |
| Number Nine | Coachlock | Mythical | Headsman, Outrider |
| Briar | Spiker | Mythical | Giantslayer, Intimate |
| The Beadle | Stub | Mythical | First Blood, Arcing |
| Scold's Bridle | Harpoon | Mythical | Desperate, Bursting |
| Fat Tuesday | Slag Mortar | Mythical | Skyborne, Leeching |
| Ash Wednesday | Furnace Hose | Mythical | Outrider, Headsman |
| Judgement | Anvil | Mythical | Bursting, Scavenging |
| The Comet | Stovepipe | Mythical | Scavenging, Kindling |
| Morning Star | Split Prism | Mythical | Quickening, Giantslayer |
| Quiet Mary | Arbalest | Mythical | Thrifty, Quickening |
| The Menagerie | Gib Hopper | Mythical | Echoing, Frostbite |
| Gallow's Humour | Ticket Punch | Mythical | Bounty, First Blood |
| The Drowning | Frost Bellows | Mythical | Intimate, Thrifty |

## Curses

One Epic in four is cursed. The curse applies to its own hits, or while it is in
hand.

| Curse | Damage | Drawback |
|---|---|---|
| Gluttonous | ×1.7 | Kills do not heal |
| Brittle | ×1.5 | You take 35% more harm |
| Thirsty | ×1.6 | Every hit eats 1 plating |

## Suit modules

Bought on the Quartermaster's SUIT tab; two are worn at a time.

| Module | Price | Effect |
|---|---|---|
| Grapple | 420 | Hauls you to a surface within 28 m at 17 m/s, for up to 1.4 s; jump lets go |
| Rebound Jets | 420 | A second jump in the air |
| Gambler | 420 | One more weapon offered |
| Trophy Hook | 420 | Better weapons offered |
| Thrusters | 340 | Dash every 0.7 s instead of 1.6 s |
| Magpie | 340 | One extra part per area |
| Ironhide | 340 | 20% less harm, 25% less healing |
| Berserker | 340 | 18% more gun damage, 15% more harm taken |
| Blast Padding | 260 | 12% less harm |
| Quiet Steps | 260 | +15% chance a monster starts asleep |
| Salvager | 260 | +20% Black Iron |
| Field Medic | 260 | Kills heal 30% more |
| Bandolier | 260 | Grenades ready 25% sooner |
| Brawler Frame | 260 | Melee hits 50% harder |
| Gunsmith | 260 | 8% more gun damage |
| Feather Frame | 260 | 20% less gravity |
| Momentum | 260 | The rush after a kill lasts 60% longer |
| Reliquary | 260 | Relics last 50% longer |
| Signal Lamp | 260 | +30% chance a monster starts asleep |
| Deep Pockets | 260 | +10% Black Iron, one extra part |

Percentages add to the war's rules; each total is limited to half or double.

## Relics

Two lie hidden in each area, in treasure or side rooms. Walk over one to take it;
you hold one at a time.

| Relic | Lasts | Effect |
|---|---|---|
| Wrath | 30 s | Triple damage |
| Haste | 30 s | 40% faster feet, double fire rate |
| Veil | 25 s | Monsters cannot pick you out |
| Aegis | 20 s | Nothing hurts |
| Vigor | 30 s | Each hit heals 2 |
| Twin | 30 s | Every hit lands twice |

## Melee weapons

One is carried. Three blows in a row (within 1.2 s after each cooldown) make a
combo; the third does ×1.5.

| Weapon | Price | Damage | Cooldown | Reach | Third blow |
|---|---|---|---|---|---|
| Fists | free | 45 | 0.6 s | 2.4 m | Throws twice as far |
| Hammer | 300 | 85 | 0.95 s | 2.6 m | Hits all within 4 m |
| Cleaver | 300 | 65 | 0.65 s | 2.6 m | ×3 damage |
| Shock Pike | 260 | 40 | 0.55 s | 3.4 m | Stuns 1.8 s (not rulers) |
| Chain Hook | 260 | 30 | 0.8 s | 6 m | ×1.5; every blow drags the target in |

## Grenades

One kind is carried. You have none until the first area is won, which gives the
Frag.

| Grenade | Price | Cooldown | Effect |
|---|---|---|---|
| Frag | 150 | 6 s | Blast: 150, radius 6.5 m |
| Slag Pot | 180 | 9 s | Burning floor, 3.2 m, 7 s, about 45 damage/s |
| Cold Flask | 200 | 10 s | Within 8 m: freezes 2.2 s, slows 5 s (not rulers) |
| Arc Web | 220 | 10 s | Within 8 m: 55 damage, stuns 1.6 s |
| Vacuum | 200 | 9 s | Within 8 m: 30 damage, drags to one spot |
| Tar Jar | 160 | 8 s | Within 8 m: slows and weakens 8 s |
| Bell | 180 | 7 s | Within 10 m: staggers, 15 damage |
| Madness | 260 | 14 s | Within 8 m: they turn on each other |
| Bloodletter | 260 | 14 s | Within 5 m: 60 damage; heals 6 each, up to 10 |
| Ward | 240 | 16 s | A 3.2 m bubble that stops shots for 8 s |
| Blink | 220 | 6 s | You arrive where it lands |
| Jarred Parasite | 320 | 20 s | The nearest within 5 m takes your side |

The Quick Bandolier upgrade takes 1 s off every cooldown.

## See also

[Weapons](weapons.md) · [Combat](combat.md) · [Monsters](monsters/README.md) ·
[Base and story](base-and-story.md) · [Controls](../guide/controls.md)
