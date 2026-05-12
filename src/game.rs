use rand::Rng;

// ── Constants ───────────────────────────────────────────────────────────────

pub const MAX_CARGO: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoodType {
    Silk,
    Tea,
    Rice,
    Salt,
    Pepper,
}

impl GoodType {
    pub fn all() -> [GoodType; 5] {
        [GoodType::Silk, GoodType::Tea, GoodType::Rice, GoodType::Salt, GoodType::Pepper]
    }

    pub fn name(self) -> &'static str {
        match self {
            GoodType::Silk => "Silk (絲)",
            GoodType::Tea => "Tea (茶)",
            GoodType::Rice => "Rice (米)",
            GoodType::Salt => "Salt (鹽)",
            GoodType::Pepper => "Pepper (椒)",
        }
    }

    pub fn short_name(self) -> &'static str {
        match self {
            GoodType::Silk => "Silk",
            GoodType::Tea => "Tea",
            GoodType::Rice => "Rice",
            GoodType::Salt => "Salt",
            GoodType::Pepper => "Pepper",
        }
    }
}

// ── Towns ───────────────────────────────────────────────────────────────────

pub struct Town {
    pub name: &'static str,
    pub chinese: &'static str,
    /// Distance to next town in days
    pub distance: u32,
    /// Base buy prices for each good
    pub base_prices: [u32; 5],
    /// Description flavor text on arrival
    pub description: &'static str,
}

pub const TOWNS: &[Town] = &[
    Town {
        name: "Quanzhou",
        chinese: "泉州",
        distance: 2,
        base_prices: [10, 8, 5, 4, 14],
        description: "A bustling international port — junks from Java, Siam, and beyond crowd the harbor. Silk and tea flow through these docks like water.",
    },
    Town {
        name: "Tong'an",
        chinese: "同安",
        distance: 2,
        base_prices: [14, 11, 4, 5, 16],
        description: "An inland farming county. Terraced rice paddies climb the hills. The air smells of wet earth and cooking fires.",
    },
    Town {
        name: "Xinghua",
        chinese: "興化",
        distance: 3,
        base_prices: [13, 10, 4, 6, 15],
        description: "A prefectural seat with a walled compound. Merchants haggle in the shadow of the official yamen.",
    },
    Town {
        name: "Fuqing",
        chinese: "福清",
        distance: 2,
        base_prices: [15, 12, 5, 3, 17],
        description: "A salt-making town on the coast. Salt pans glisten in the sun and fishermen mend their nets by the shore.",
    },
    Town {
        name: "Fuzhou",
        chinese: "福州",
        distance: 0,
        base_prices: [22, 18, 8, 9, 25],
        description: "The provincial capital. The great Min River carries goods from the interior. This is the end of the road.",
    },
];

// ── Game State ──────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GamePhase {
    Title,
    Town,
    TravelSetup,
    TravelLeg,
    Event,
    GameOver,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speed {
    Fast,
    Normal,
    Careful,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rations {
    Generous,
    Standard,
    Frugal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Scouts {
    Ahead,
    Flank,
    None,
}

#[derive(Debug, Clone)]
pub struct CargoSlot(pub GoodType);

#[derive(Debug, Clone)]
pub struct EventChoice {
    pub key: char,
    pub label: String,
    pub outcome: String,
    pub effects: Vec<Effect>,
}

#[derive(Debug, Clone)]
pub struct GameEvent {
    pub title: &'static str,
    pub setup_text: String,
    pub choices: Vec<EventChoice>,
}

#[derive(Debug, Clone)]
pub enum Effect {
    Silver(i32),
    Supplies(i32),
    Morale(i32),
    Wagon(i32),
    GainCargo(GoodType),
    RemoveFirstCargo,
}

// ── The Game ────────────────────────────────────────────────────────────────

pub struct Game {
    pub phase: GamePhase,
    pub current_town: usize,
    pub silver: u32,
    pub supplies: u32,
    pub morale: u8,
    pub wagon_health: u8,
    pub cargo: Vec<CargoSlot>,
    pub leg: usize,
    pub days_elapsed: u32,

    // Market state
    pub current_prices: [u32; 5],

    // Travel setup state
    pub chosen_speed: Speed,
    pub chosen_rations: Rations,
    pub chosen_scouts: Scouts,

    // Travel leg state
    pub leg_days: u32,
    pub leg_supplies_used: u32,
    pub leg_wagon_damage: u8,
    pub leg_morale_change: i32,
    pub leg_distance_remaining: u32,

    // Event state
    pub current_event: Option<GameEvent>,
    pub event_result: Option<String>,

    // Game over state
    pub final_message: String,
    pub did_win: bool,

    // Message log
    pub log_messages: Vec<String>,

    // Travel setup step tracking
    pub setup_step: u8, // 0=speed, 1=rations, 2=scouts, 3=confirmed

    // Animation tick for travel
    pub travel_tick: u32,

    // Sell mode state
    pub sell_pending: bool,
}

impl Game {
    pub fn new() -> Self {
        Game {
            phase: GamePhase::Title,
            current_town: 0,
            silver: 150,
            supplies: 25,
            morale: 80,
            wagon_health: 100,
            cargo: Vec::new(),
            leg: 0,
            days_elapsed: 0,
            current_prices: [0; 5],
            chosen_speed: Speed::Normal,
            chosen_rations: Rations::Standard,
            chosen_scouts: Scouts::Flank,
            leg_days: 0,
            leg_supplies_used: 0,
            leg_wagon_damage: 0,
            leg_morale_change: 0,
            leg_distance_remaining: 0,
            current_event: None,
            event_result: None,
            final_message: String::new(),
            did_win: false,
            log_messages: Vec::new(),
            setup_step: 0,
            travel_tick: 0,
            sell_pending: false,
        }
    }

    pub fn current_town_name(&self) -> &'static str {
        TOWNS[self.current_town].name
    }

    pub fn current_town_chinese(&self) -> &'static str {
        TOWNS[self.current_town].chinese
    }

    pub fn cargo_count_of(&self, good: GoodType) -> usize {
        self.cargo.iter().filter(|s| s.0 == good).count()
    }

    pub fn cargo_count(&self) -> usize {
        self.cargo.len()
    }

    pub fn is_cargo_full(&self) -> bool {
        self.cargo.len() >= MAX_CARGO
    }

    // ── Price Generation ────────────────────────────────────────────────────

    pub fn generate_prices(&mut self) {
        let mut rng = rand::thread_rng();
        let town = &TOWNS[self.current_town];
        for i in 0..5 {
            let base = town.base_prices[i] as f64;
            let variation = rng.gen_range(0.8..1.2);
            let price = (base * variation).round() as u32;
            self.current_prices[i] = price.max(1);
        }
    }

    pub fn buy_price(&self, good: GoodType) -> u32 {
        self.current_prices[good as usize]
    }

    pub fn sell_price(&self, good: GoodType) -> u32 {
        // Sell at 70% of current buy price
        ((self.current_prices[good as usize] as f64) * 0.7).round() as u32
    }

    // ── Buying and Selling ───────────────────────────────────────────────────

    pub fn buy_good(&mut self, good: GoodType) -> Result<String, String> {
        if self.is_cargo_full() {
            return Err("Your wagon is full!".to_string());
        }
        let price = self.buy_price(good);
        if self.silver < price {
            return Err(format!("Need {} silver, have {}", price, self.silver));
        }
        self.silver -= price;
        self.cargo.push(CargoSlot(good));
        Ok(format!("Bought 1 {} for {} silver.", good.short_name(), price))
    }

    pub fn sell_good(&mut self, index: usize) -> Result<String, String> {
        if index >= self.cargo.len() {
            return Err("Invalid cargo slot.".to_string());
        }
        let good = self.cargo[index].0;
        let price = self.sell_price(good);
        self.silver += price;
        self.cargo.remove(index);
        Ok(format!("Sold 1 {} for {} silver.", good.short_name(), price))
    }

    // ── Rest ────────────────────────────────────────────────────────────────

    pub fn rest(&mut self) -> String {
        if self.supplies < 3 {
            return "Not enough supplies to rest!".to_string();
        }
        self.supplies -= 2;
        let morale_gain = 15.min(100 - self.morale as u32) as u8;
        self.morale = (self.morale + 10).min(100);
        let repair = 10.min(100 - self.wagon_health as u32) as u8;
        self.wagon_health = (self.wagon_health + 8).min(100);
        if self.silver >= 5 {
            self.silver -= 5;
            format!(
                "Rested in the inn. Morale +{} (now {}), Wagon repaired +{} (now {}). Cost: 2 supplies, 5 silver.",
                morale_gain, self.morale, repair, self.wagon_health
            )
        } else {
            self.morale = (self.morale as i32 - 5).max(0) as u8;
            format!(
                "Slept in the stable. Morale +{} (now {}). No silver for proper repairs.",
                morale_gain.max(5) - 5, self.morale
            )
        }
    }

    // ── Travel Setup ────────────────────────────────────────────────────────

    pub fn start_travel_setup(&mut self) {
        self.phase = GamePhase::TravelSetup;
        self.setup_step = 0;
        self.chosen_speed = Speed::Normal;
        self.chosen_rations = Rations::Standard;
        self.chosen_scouts = Scouts::Flank;
    }

    pub fn confirm_travel(&mut self) {
        // Calculate leg details
        let town = &TOWNS[self.current_town];
        let distance = town.distance;

        let days = match self.chosen_speed {
            Speed::Fast => (distance as f64 * 0.6).ceil().max(1.0) as u32,
            Speed::Normal => distance,
            Speed::Careful => (distance as f64 * 1.5).ceil() as u32,
        };

        let supplies_per_day = match self.chosen_rations {
            Rations::Generous => 2,
            Rations::Standard => 1,
            Rations::Frugal => 1, // half rounded up, handled below
        };

        let frugal_adj = match self.chosen_rations {
            Rations::Frugal => 0.5,
            _ => 1.0,
        };
        let supplies_used = ((days as f64) * (supplies_per_day as f64) * frugal_adj).ceil() as u32;

        let wagon_damage = match self.chosen_speed {
            Speed::Fast => 15,
            Speed::Normal => 5,
            Speed::Careful => 2,
        };

        let morale_change = match self.chosen_rations {
            Rations::Generous => 5,
            Rations::Standard => 0,
            Rations::Frugal => -10,
        };

        // Apply supply consumption immediately
        if self.supplies < supplies_used {
            // Will cause game over during travel
        }

        self.leg_days = days;
        self.leg_supplies_used = supplies_used;
        self.leg_wagon_damage = wagon_damage as u8;
        self.leg_morale_change = morale_change;
        self.leg_distance_remaining = distance; // in days-equivalent
        self.travel_tick = 0;

        self.phase = GamePhase::TravelLeg;
    }

    /// Called each "step" of the travel leg. Returns true if leg is still in progress.
    pub fn travel_step(&mut self) -> bool {
        self.travel_tick += 1;

        // First tick: consume supplies
        if self.travel_tick == 1 {
            // Apply supplies
            if self.supplies < self.leg_supplies_used {
                self.supplies = 0;
                self.trigger_game_over(false, "Your supplies ran out on the road. The porters abandoned you.");
                return false;
            }
            self.supplies -= self.leg_supplies_used;

            // Apply wagon damage
            let new_wagon = (self.wagon_health as i32) - (self.leg_wagon_damage as i32);
            if new_wagon <= 0 {
                self.wagon_health = 0;
                self.trigger_game_over(false, "Your wagon finally gave out on a muddy stretch of road. The axle shattered beyond repair.");
                return false;
            }
            self.wagon_health = new_wagon as u8;

            // Apply morale
            let new_morale = (self.morale as i32) + self.leg_morale_change;
            if new_morale <= 0 {
                self.morale = 0;
                self.trigger_game_over(false, "Your porters have had enough. They set down their loads and vanish into the mist. You are alone.");
                return false;
            }
            self.morale = new_morale.min(100) as u8;

            // Scout bonus for events
            // (used during event generation)

            self.days_elapsed += self.leg_days;
        }

        // Short "animation": just 3 ticks then done
        if self.travel_tick >= 3 {
            // Check for random event
            let has_event = self.roll_for_event();
            if has_event {
                return true; // Leg phase persists; event will fire next
            } else {
                // No event — advance to next town
                self.advance_town();
                return false;
            }
        }
        true // still traveling
    }

    fn roll_for_event(&mut self) -> bool {
        let mut rng = rand::thread_rng();

        // Scout adjustment
        let event_chance = match self.chosen_scouts {
            Scouts::Ahead => 0.30, // scouts reduce ambush but not other events much
            Scouts::Flank => 0.40,
            Scouts::None => 0.50,
        };

        let roll: f64 = rng.gen();
        if roll > event_chance {
            return false;
        }

        // Pick a random event
        let events = [
            self::event_bandit_ambush,
            self::event_broken_axle,
            self::event_tax_official,
            self::event_mountain_shrine,
            self::event_merchant_caravan,
            self::event_village_in_need,
            self::event_storm,
        ];

        let idx = rng.gen_range(0..events.len());
        let event = events[idx](self);
        self.current_event = Some(event);
        self.phase = GamePhase::Event;
        true
    }

    pub fn resolve_event(&mut self, choice_idx: usize) {
        if let Some(event) = self.current_event.take() {
            if choice_idx < event.choices.len() {
                let choice = event.choices[choice_idx].clone();
                self.event_result = Some(choice.outcome.clone());
                for effect in choice.effects {
                    self.apply_effect(effect);
                }
            } else {
                self.event_result = Some("You hesitated and the moment passed. Nothing happens.".to_string());
            }
        }

        // Check for game over triggered by event effects
        if self.phase != GamePhase::GameOver {
            self.advance_town();
        }
    }

    fn apply_effect(&mut self, effect: Effect) {
        match effect {
            Effect::Silver(amt) => {
                if amt < 0 {
                    let loss = (-amt) as u32;
                    self.silver = self.silver.saturating_sub(loss.min(self.silver));
                } else {
                    self.silver += amt as u32;
                }
            }
            Effect::Supplies(amt) => {
                if amt < 0 {
                    let loss = (-amt) as u32;
                    self.supplies = self.supplies.saturating_sub(loss.min(self.supplies));
                } else {
                    self.supplies += amt as u32;
                }
                if self.supplies == 0 {
                    self.trigger_game_over(false, "Your supplies ran out. There is no road ahead without food.");
                }
            }
            Effect::Morale(amt) => {
                let new = (self.morale as i32) + amt;
                if new <= 0 {
                    self.morale = 0;
                    self.trigger_game_over(false, "Your porters have had enough. They abandon you on the road.");
                } else {
                    self.morale = new.min(100) as u8;
                }
            }
            Effect::Wagon(amt) => {
                if amt < 0 {
                    let dmg = (-amt) as u8;
                    if self.wagon_health <= dmg {
                        self.wagon_health = 0;
                        self.trigger_game_over(false, "Your wagon breaks down completely. You cannot continue.");
                    } else {
                        self.wagon_health -= dmg;
                    }
                } else {
                    self.wagon_health = (self.wagon_health + amt as u8).min(100);
                }
            }
            Effect::GainCargo(good) => {
                if !self.is_cargo_full() {
                    self.cargo.push(CargoSlot(good));
                }
            }
            Effect::RemoveFirstCargo => {
                if !self.cargo.is_empty() {
                    self.cargo.remove(0);
                }
            }
        }
    }

    fn advance_town(&mut self) {
        self.current_town += 1;
        self.leg += 1;
        self.current_event = None;
        self.event_result = None;

        if self.current_town >= TOWNS.len() {
            // Reached Fuzhou and beyond — win!
            let cargo_value: u32 = self.cargo.iter().map(|s| TOWNS[TOWNS.len() - 1].base_prices[s.0 as usize]).sum();
            let total = self.silver + cargo_value;
            self.did_win = true;
            self.trigger_game_over(true, &format!(
                "You arrive at Fuzhou! The journey is complete.\n\n\
                 Final silver: {} taels\nCargo value: {} taels\nTotal profit: {} taels\nDays elapsed: {}\n\n\
                 Your caravan survived the bandits, the storms, and the tax officials. \
                 The tea and silk you carried will reach the capital. A good season.",
                self.silver, cargo_value, total, self.days_elapsed
            ));
        } else {
            self.phase = GamePhase::Town;
            self.generate_prices();
            if self.morale < 30 {
                self.log_messages.push("Your porters look weary. Consider resting before the next leg.".to_string());
            }
            if self.wagon_health < 30 {
                self.log_messages.push("The wagon groans ominously. Repairs are overdue.".to_string());
            }
        }
    }

    fn trigger_game_over(&mut self, win: bool, message: &str) {
        self.did_win = win;
        self.final_message = message.to_string();
        self.phase = GamePhase::GameOver;
    }

    // ── Setup step handling ─────────────────────────────────────────────────

    pub fn set_speed(&mut self, speed: Speed) {
        self.chosen_speed = speed;
        self.setup_step = 1;
    }

    pub fn set_rations(&mut self, rations: Rations) {
        self.chosen_rations = rations;
        self.setup_step = 2;
    }

    pub fn set_scouts(&mut self, scouts: Scouts) {
        self.chosen_scouts = scouts;
        self.setup_step = 3;
    }

    pub fn go_back_setup(&mut self) {
        if self.setup_step > 0 {
            self.setup_step -= 1;
        }
    }
}

// ── Event Definitions ───────────────────────────────────────────────────────

fn event_bandit_ambush(game: &Game) -> GameEvent {
    let scouts_helped = if matches!(game.chosen_scouts, Scouts::Ahead) {
        true
    } else {
        false
    };

    let setup = if scouts_helped {
        "Your scouts spotted movement ahead — bandits hiding in the bamboo grove.\n\
         You have time to prepare. They demand a toll: 30 silver or one cargo.\n\
         If you fight, your scouts give you an edge."
            .to_string()
    } else {
        "Bandits swarm out of the bamboo! They surround your caravan with drawn blades.\n\
         Their leader demands 30 silver or they'll take it by force."
            .to_string()
    };

    GameEvent {
        title: "Bandit Ambush!",
        setup_text: setup,
        choices: vec![
            EventChoice {
                key: '1',
                label: "Pay the toll (30 silver)".to_string(),
                outcome: "You hand over 30 silver. The bandits count it and melt back into the bamboo. Your caravan is shaken but safe.".to_string(),
                effects: vec![Effect::Silver(-30)],
            },
            EventChoice {
                key: '2',
                label: "Fight them off! (morale check)".to_string(),
                outcome: if game.morale >= 50 {
                    "Your porters grab staves and rocks. With fierce determination, they drive the bandits off! \
                     A few bruises, but the caravan holds.".to_string()
                } else {
                    "Your porters are too demoralized to fight effectively. The bandits help themselves to some of your \
                     supplies and vanish.".to_string()
                },
                effects: if game.morale >= 50 {
                    vec![Effect::Morale(5)]
                } else {
                    vec![Effect::Supplies(-5), Effect::Morale(-5)]
                },
            },
            EventChoice {
                key: '3',
                label: "Sacrifice some cargo".to_string(),
                outcome: "You toss a bundle of goods to the bandits. They squabble over it while your caravan hurries past.".to_string(),
                effects: vec![Effect::RemoveFirstCargo],
            },
        ],
    }
}

fn event_broken_axle(_game: &Game) -> GameEvent {
    GameEvent {
        title: "Broken Axle",
        setup_text: "A sickening crack echoes from under the wagon. The rear wheel wobbles dangerously.\n\
                     The axle is splintered. You need to decide quickly before it gives way completely."
            .to_string(),
        choices: vec![
            EventChoice {
                key: '1',
                label: "Pay for repairs (15 silver)".to_string(),
                outcome: "A nearby village has a carpenter. He fashions a new axle from seasoned oak. \
                         The wagon is as good as new.".to_string(),
                effects: vec![Effect::Silver(-15)],
            },
            EventChoice {
                key: '2',
                label: "Field repair (wagon -25)".to_string(),
                outcome: "You bind the crack with rope and green wood. It will hold — for now. \
                         But the wagon groans with every jolt.".to_string(),
                effects: vec![Effect::Wagon(-25)],
            },
            EventChoice {
                key: '3',
                label: "Abandon some cargo".to_string(),
                outcome: "You lighten the load, leaving a bundle by the roadside. The wheel holds. Less profit, but the journey continues.".to_string(),
                effects: vec![Effect::RemoveFirstCargo],
            },
        ],
    }
}

fn event_tax_official(game: &Game) -> GameEvent {
    let has_goods = !game.cargo.is_empty();
    GameEvent {
        title: "Tax Official",
        setup_text: "A man in the green robe of a minor official blocks the road, flanked by two bored-looking runners.\n\
                     He demands to inspect your cargo for unpaid duties."
            .to_string(),
        choices: {
            let mut choices = vec![
                EventChoice {
                    key: '1',
                    label: "Bribe him with silver (25)".to_string(),
                    outcome: "Silver changes hands discreetly. The official pronounces your cargo 'in order' and waves you through with a thin smile.".to_string(),
                    effects: vec![Effect::Silver(-25)],
                },
                EventChoice {
                    key: '2',
                    label: "Plead poverty".to_string(),
                    outcome: if game.morale >= 60 {
                        "Your dignified bearing gives the official pause. He lets you off with a warning. \
                         The porters are relieved.".to_string()
                    } else {
                        "The official sneers at your shabby appearance and levies a 20-silver fine for 'improper documentation.'".to_string()
                    },
                    effects: if game.morale >= 60 {
                        vec![Effect::Morale(5)]
                    } else {
                        vec![Effect::Silver(-20), Effect::Morale(-5)]
                    },
                },
            ];
            if has_goods {
                choices.push(EventChoice {
                    key: '3',
                    label: "Offer silk or tea as tribute".to_string(),
                    outcome: "You press a fine bundle into his hands. He examines it, nods approvingly, and steps aside. \
                             'A connoisseur,' he murmurs.".to_string(),
                    effects: vec![Effect::RemoveFirstCargo],
                });
            }
            choices
        },
    }
}

fn event_mountain_shrine(_game: &Game) -> GameEvent {
    GameEvent {
        title: "Mountain Shrine",
        setup_text: "Tucked into the hillside, a small shrine to Mazu, goddess of the sea and travelers, comes into view.\n\
                     Incense smoke curls from a bronze burner. A few coins glint in the offering box."
            .to_string(),
        choices: vec![
            EventChoice {
                key: '1',
                label: "Make an offering (5 silver)".to_string(),
                outcome: "You light incense and leave a coin. A sense of peace settles over the caravan. \
                         Mazu smiles upon your journey.".to_string(),
                effects: vec![Effect::Silver(-5), Effect::Morale(15)],
            },
            EventChoice {
                key: '2',
                label: "Rest by the shrine".to_string(),
                outcome: "You rest in the shade of the shrine. The porters share stories of the sea. \
                         A quiet afternoon restores spirits.".to_string(),
                effects: vec![Effect::Supplies(-2), Effect::Morale(8)],
            },
            EventChoice {
                key: '3',
                label: "Press on".to_string(),
                outcome: "You salute the shrine and move on. The road waits for no one.".to_string(),
                effects: vec![],
            },
        ],
    }
}

fn event_merchant_caravan(game: &Game) -> GameEvent {
    let has_rice = game.cargo_count_of(GoodType::Rice) > 0;
    GameEvent {
        title: "Merchant Caravan",
        setup_text: "A train of laden mules approaches from the opposite direction. The lead merchant hails you.\n\
                     'Good day, fellow traveler! My cargo master misjudged — I've too much pepper and too little rice. Trade?'"
            .to_string(),
        choices: {
            let mut choices = vec![
                EventChoice {
                    key: '1',
                    label: "Buy pepper cheap (20 silver)".to_string(),
                    outcome: "The merchant is true to his word — high-quality pepper at a fair price. Your cargo diversifies.".to_string(),
                    effects: vec![Effect::Silver(-20), Effect::GainCargo(GoodType::Pepper)],
                },
                EventChoice {
                    key: '2',
                    label: "Decline politely".to_string(),
                    outcome: "You wish each other safe travels and continue on your respective roads.".to_string(),
                    effects: vec![],
                },
            ];
            if has_rice {
                choices.insert(1, EventChoice {
                    key: '3',
                    label: "Trade rice for pepper".to_string(),
                    outcome: "You trade a sack of rice for a sack of pepper. Both merchants satisfied. \
                             Pepper will fetch a better price in the cities.".to_string(),
                    effects: vec![Effect::RemoveFirstCargo, Effect::GainCargo(GoodType::Pepper)],
                });
            }
            choices
        },
    }
}

fn event_village_in_need(_game: &Game) -> GameEvent {
    GameEvent {
        title: "Village in Need",
        setup_text: "An elder approaches from a cluster of huts. The village granary was damaged in last week's storm.\n\
                     'Honored merchant, we have silver but the markets are far. Could you spare some supplies? We would be grateful.'"
            .to_string(),
        choices: vec![
            EventChoice {
                key: '1',
                label: "Donate 5 supplies".to_string(),
                outcome: "The villagers are overjoyed. They share a hot meal with your porters and point out a safe spring ahead. \
                         Your reputation grows.".to_string(),
                effects: vec![Effect::Supplies(-5), Effect::Morale(10)],
            },
            EventChoice {
                key: '2',
                label: "Donate 10 silver".to_string(),
                outcome: "The elder accepts the silver with a bow. Your porters appreciate your generosity. \
                         A small kindness goes a long way.".to_string(),
                effects: vec![Effect::Silver(-10), Effect::Morale(5)],
            },
            EventChoice {
                key: '3',
                label: "Regretfully decline".to_string(),
                outcome: "You explain you cannot spare the resources. The elder nods sadly and returns to the village. \
                         The porters are quiet for the rest of the day.".to_string(),
                effects: vec![Effect::Morale(-3)],
            },
        ],
    }
}

fn event_storm(_game: &Game) -> GameEvent {
    GameEvent {
        title: "Violent Storm",
        setup_text: "The sky darkens without warning. A howling wind whips dust into your eyes.\n\
                     Rain begins to fall in sheets. The road ahead is turning to mud before your eyes."
            .to_string(),
        choices: vec![
            EventChoice {
                key: '1',
                label: "Shelter in place (lose 3 days)".to_string(),
                outcome: "You find a rock overhang and huddle beneath it. The storm rages for hours, then passes. \
                         Damp but safe.".to_string(),
                effects: vec![Effect::Supplies(-3)],
            },
            EventChoice {
                key: '2',
                label: "Press through (wagon -20)".to_string(),
                outcome: "You push through the mud and rain. The wagon takes a beating but stays together. \
                         The porters are miserable but determined.".to_string(),
                effects: vec![Effect::Wagon(-20), Effect::Morale(-5)],
            },
            EventChoice {
                key: '3',
                label: "Find a dry riverbed".to_string(),
                outcome: "You spot a dry wash that offers some shelter. Not ideal, but better than nothing. \
                         The storm rages overhead while you wait.".to_string(),
                effects: vec![Effect::Supplies(-1)],
            },
        ],
    }
}
