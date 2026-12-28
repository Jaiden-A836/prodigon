# Monster roster

Every species except the [rulers](bosses.md), from `enemy/species.rs`. Behaviour,
attacks and status effects are in [monsters](README.md).

- Speed, health and damage are before mission rules, traits and strains.
- Engage is the range at which an unroused monster starts on you.
- Cost is what it takes from a room's spawn budget.
- "A / B" attacks: A from afar, B once you are within B's commit range.

## Where they appear

Each danger level adds to the ones below it; danger 5 adds nothing new.

| Danger | Added |
|---|---|
| 1 | Gnasher, Retcher, Warden, Ramhound, Leechling |
| 2 | Skitter, Bloater, Hulk, Carver, Kilnback, Cinderwasp, Drummer, Skullcap |
| 3 | Creeper, Shrike, Tether, Stitcher, Mimic, Smelter, Drowner, Hookwing, Gasbag, Censer, Shellbearer, Lamplighter, Spinegraft, Splitlouse |
| 4 | Sightline, Bulwark, Slab, Frostjaw, Wraith, Vulture Engine, Mender, Gravecaller, Valve Priest, Swellworm, Puppeteer |

Three are met in one region only: Chorister (Cathedral), Ashwalker (Ash Fields)
and Surgeon (Hospital). The Nest is a Purge objective, and the Keystone belongs to
ruler fights. The terminal [sectors](../sectors.md) use only Gnasher, Retcher,
Warden and Hulk.

## Fodder

| Species | Role | Health | Speed (m/s) | Radius × height (m) | Engage (m) | Cooldown (s) | Kill heal | Cost | Attacks | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| Gnasher | Fodder | 30 | 7.2 | 0.4 × 1.1 | 50 | 0.5 | 5 | 1 | Bite | Pounces; does not need sight |
| Retcher | Fodder | 30 | 7.2 | 0.4 × 1.1 | 50 | 0.5 | 5 | 2 | Spit | Needs sight |
| Skitter | Fodder | 12 | 8.4 | 0.3 × 0.6 | 50 | 0.4 | 2 | 1 | Bite | Tiny, comes in numbers; never raised |
| Bloater | Fodder | 70 | 3.6 | 0.6 × 1.5 | 50 | 0.5 | 5 | 3 | Burst | Bursts when it reaches you or dies: 4 m blast |
| Creeper | Fodder | 25 | 7.8 | 0.4 × 0.8 | 50 | 0.5 | 5 | 2 | Bite | Hangs from the ceiling; drops when you are within 7 m or it is hurt |
| Shrike | Fodder | 40 | 4.5 | 0.45 × 0.9 | 50 | 1.6 | 5 | 3 | Glob | Flies; needs sight |
| Ramhound | Fodder | 60 | 6 | 0.55 × 1 | 50 | 1.4 | 5 | 2 | Charge / Bite |  |
| Leechling | Fodder | 16 | 7.6 | 0.3 × 0.55 | 50 | 0.5 | 5 | 1 | Bite |  |
| Carver | Fodder | 55 | 7 | 0.4 × 1.7 | 50 | 0.9 | 5 | 2 | Lunge | Two blades |
| Chorister | Fodder | 70 | 4.2 | 0.4 × 1.9 | 50 | 1.8 | 5 | 3 | Volley / Bite | Cathedral only |
| Ashwalker | Fodder | 160 | 3.6 | 0.7 × 2.3 | 50 | 1.6 | 5 | 4 | Charge / Slam | Ash Fields only |
| Surgeon | Fodder | 90 | 5.4 | 0.4 × 1.9 | 50 | 1.4 | 5 | 3 | Hook / Lunge | Hospital only |
| Mimic | Fodder | 110 | 6.4 | 0.6 × 1 | 6 | 0.8 | 5 | 3 | Lunge / Bite | Waits until you are very close |
| Cinderwasp | Fodder | 14 | 6 | 0.3 × 0.5 | 50 | 1.4 | 5 | 1 | Spit | Flies; needs sight |
| Gasbag | Fodder | 60 | 2.2 | 0.75 × 1.4 | 50 | 0.5 | 5 | 3 | Burst | Drifts; bursts like the Bloater |
| Hookwing | Fodder | 45 | 6.5 | 0.4 × 0.9 | 50 | 1.6 | 5 | 3 | Lunge | Flies and swoops; needs sight |

## Duelists

Duelists need line of sight to start an attack and circle you at 9 to 15 m.

| Species | Role | Health | Speed (m/s) | Radius × height (m) | Engage (m) | Cooldown (s) | Kill heal | Cost | Attacks | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| Warden | Duelist | 140 | 5 | 0.45 × 2.1 | 38 | 1.2 | 30 | 5 | Bolt / Lunge | Loses the shot or the blade with the matching arm |
| Tether | Duelist | 120 | 4.4 | 0.45 × 2.1 | 38 | 2 | 30 | 5 | Hook / Lunge | Drags you in |
| Sightline | Duelist | 90 | 3.8 | 0.45 × 2.1 | 55 | 2.4 | 30 | 5 | Snipe | Visible aim that locks 0.3 s before firing |
| Smelter | Duelist | 170 | 4.2 | 0.45 × 2.1 | 38 | 1.8 | 30 | 5 | Barrage / Slam |  |
| Drowner | Duelist | 130 | 4.6 | 0.45 × 2.1 | 38 | 1.2 | 30 | 5 | Hook / Slam |  |
| Frostjaw | Duelist | 180 | 4.4 | 0.6 × 2.1 | 38 | 1.2 | 30 | 5 | Glob / Lunge |  |
| Wraith | Duelist | 85 | 5.6 | 0.45 × 1.8 | 38 | 1.2 | 30 | 6 | Bolt / Lunge | Floats |

## Anchors

Anchors cannot be staggered, and others walk around them. Walking ones hold a post.

| Species | Role | Health | Speed (m/s) | Radius × height (m) | Engage (m) | Cooldown (s) | Kill heal | Cost | Attacks | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| Hulk | Anchor | 360 | 1.7 | 1 × 2.6 | 24 | 1.4 | 40 | 10 | Shockwave, Barrage | Shockwave within 10 m; farther, Barrage with every third a Shockwave |
| Bulwark | Anchor | 300 | 2.6 | 0.8 × 2.3 | 24 | 1.4 | 40 | 10 | Slam | Front hits do 10% unless from a blast; turns at 1.4 rad/s |
| Kilnback | Anchor | 300 | 1.5 | 1 × 2.4 | 24 | 1.4 | 40 | 10 | Barrage / Slam |  |
| Slab | Anchor | 520 | 1.2 | 1.1 × 2.6 | 24 | 1.4 | 40 | 13 | Charge / Slam | Flinches only at 220 damage |
| Vulture Engine | Anchor | 280 | 2.4 | 1 × 1.8 | 34 | 1.4 | 40 | 10 | Barrage / Volley | Flies |
| Nest | Anchor | 260 | 0 | 0.9 × 1.4 | 18 | 4 | 30 | 10 | Hatch | Rooted; hatches Skitters, at most 6 per room; leaves no body |

## Support

Those with an aura only strike what is within 5 m. They back away from you.
An aura stops while its owner sleeps or flinches.

| Species | Role | Health | Speed (m/s) | Radius × height (m) | Engage (m) | Cooldown (s) | Kill heal | Cost | Attacks | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| Censer | Support | 90 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Slam | Fouls the ground it walks: 1.6 m patches, 8 damage/s for 4 s |
| Gravecaller | Support | 90 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Raise / Slam | Raises a corpse as a Gnasher; with none, strikes only what comes close |
| Valve Priest | Support | 100 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Slam | Every 2 s restores shot-off parts within 9 m |
| Mender | Support | 80 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Slam | Heals one in sight within 9 m at 25/s |
| Shellbearer | Support | 160 | 3.2 | 0.6 × 1.9 | 30 | 2 | 30 | 5 | Slam | Halves damage to others within 7 m |
| Drummer | Support | 90 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Slam | Others within 9 m move 35% faster |
| Lamplighter | Support | 50 | 6 | 0.45 × 1.9 | 30 | 2 | 30 | 3 | Slam | Wakes sleepers within 15 m |
| Stitcher | Support | 110 | 4.2 | 0.45 × 2 | 38 | 3 | 30 | 6 | Raise, else Spit | Raises a corpse within 12 m in sight as a Gnasher |
| Puppeteer | Support | 110 | 4 | 0.45 × 1.9 | 30 | 2 | 30 | 5 | Slam | Others within 12 m move 35% faster; its death stuns them 1.5 s |

## Parasites

A parasite that is awake crawls to a walking host within 14 m that it can see,
and can be shot on the way. Hosts are never flyers, aura bearers, rulers, Nests
or other parasites, and carry one rider.

| Species | Role | Health | Speed (m/s) | Radius × height (m) | Engage (m) | Cooldown (s) | Kill heal | Cost | Attacks | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| Skullcap | Fodder | 14 | 6.5 | 0.25 × 0.45 | 50 | 0.6 | 2 | 2 | Bite | Host gets up once at 40% health; at its death the Skullcap drops off |
| Spinegraft | Fodder | 14 | 6.5 | 0.25 × 0.6 | 50 | 0.6 | 2 | 2 | Bite | Every second attack of the host is a Bolt |
| Swellworm | Fodder | 20 | 6.5 | 0.25 × 0.45 | 50 | 0.6 | 2 | 2 | Bite | Host health +60%, body +20% |
| Splitlouse | Fodder | 14 | 8 | 0.25 × 0.45 | 50 | 0.6 | 2 | 2 | Bite | Host becomes two, each with half health |

## Keystone

The part of a ruler's [trick](bosses.md#tricks) that you shoot: 120 health,
rooted, does nothing, heals nothing, and crumbles with the ruler.

## See also

[Monsters](README.md) · [Rulers](bosses.md) · [Combat](../combat.md) ·
[Missions](../missions.md) · [Levels](../levels.md)
