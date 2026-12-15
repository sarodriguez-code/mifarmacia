//! Datos de la app. Los nombres de los campos coinciden con el JSON que la versión
//! anterior guardaba en localStorage, así que los datos ya guardados se siguen leyendo.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Direction {
    #[default]
    Straight,
    Right,
    Left,
}

impl Direction {
    pub const ALL: [Direction; 3] = [Direction::Straight, Direction::Right, Direction::Left];

    pub fn key(self) -> &'static str {
        match self {
            Direction::Straight => "straight",
            Direction::Right => "right",
            Direction::Left => "left",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "right" => Direction::Right,
            "left" => Direction::Left,
            _ => Direction::Straight,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Direction::Straight => "Recto",
            Direction::Right => "Derecha",
            Direction::Left => "Izquierda",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct RouteStep {
    pub image: String,
    pub landmark: String,
    pub position: String,
    pub instruction: String,
    pub direction: Direction,
}

impl Default for RouteStep {
    fn default() -> Self {
        Self {
            image: String::new(),
            landmark: String::new(),
            position: "50%".into(),
            instruction: String::new(),
            direction: Direction::Straight,
        }
    }
}

pub fn example_steps() -> Vec<RouteStep> {
    vec![
        RouteStep {
            image: "/hito-panaderia.webp".into(),
            landmark: "Panadería con un toldo rojo".into(),
            position: "50%".into(),
            instruction: "Camina recto hasta la panadería".into(),
            direction: Direction::Straight,
        },
        RouteStep {
            image: "/hito-derecha.webp".into(),
            landmark: "Esquina con una fachada clara y contraventanas verdes".into(),
            position: "64%".into(),
            instruction: "Gira en esta esquina".into(),
            direction: Direction::Right,
        },
        RouteStep {
            image: "/hito-izquierda.webp".into(),
            landmark: "Esquina con una fachada de azulejos azules".into(),
            position: "32%".into(),
            instruction: "Gira en esta esquina".into(),
            direction: Direction::Left,
        },
    ]
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RouteKey {
    Out,
    Back,
}

impl RouteKey {
    pub fn name(self) -> &'static str {
        match self {
            RouteKey::Out => "Casa → Farmacia",
            RouteKey::Back => "Farmacia → Casa",
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Routes {
    pub out: Vec<RouteStep>,
    pub back: Vec<RouteStep>,
}

impl Default for Routes {
    fn default() -> Self {
        Self { out: example_steps(), back: Vec::new() }
    }
}

impl Routes {
    pub fn get(&self, key: RouteKey) -> &Vec<RouteStep> {
        match key {
            RouteKey::Out => &self.out,
            RouteKey::Back => &self.back,
        }
    }

    pub fn set(&mut self, key: RouteKey, steps: Vec<RouteStep>) {
        match key {
            RouteKey::Out => self.out = steps,
            RouteKey::Back => self.back = steps,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reading {
    Pictograms,
    #[default]
    Uppercase,
    Autonomous,
}

impl Reading {
    pub fn key(self) -> &'static str {
        match self {
            Reading::Pictograms => "pictograms",
            Reading::Uppercase => "uppercase",
            Reading::Autonomous => "autonomous",
        }
    }

    pub fn from_key(key: &str) -> Self {
        match key {
            "pictograms" => Reading::Pictograms,
            "autonomous" => Reading::Autonomous,
            _ => Reading::Uppercase,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextSize {
    #[default]
    Regular,
    Large,
}

impl TextSize {
    pub fn key(self) -> &'static str {
        match self {
            TextSize::Regular => "regular",
            TextSize::Large => "large",
        }
    }

    pub fn from_key(key: &str) -> Self {
        if key == "large" { TextSize::Large } else { TextSize::Regular }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Profile {
    pub full_name: String,
    pub preferred: String,
    pub birth: String,
    pub address: String,
    pub reading: Reading,
    pub hand: String,
    pub fine_motor: bool,
    pub text_size: TextSize,
}

impl Default for Profile {
    fn default() -> Self {
        Self {
            full_name: String::new(),
            preferred: "Ane".into(),
            birth: String::new(),
            address: String::new(),
            reading: Reading::Uppercase,
            hand: String::new(),
            fine_motor: false,
            text_size: TextSize::Regular,
        }
    }
}

#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Contact {
    pub name: String,
    pub relation: String,
    pub phone: String,
}

#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Contacts {
    pub primary: Contact,
    pub secondary: Contact,
}

#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Pharmacy {
    pub id: String,
    pub name: String,
    pub address: String,
    pub hours: String,
    pub pharmacist: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Safety {
    pub radius: u32,
    pub delay: u32,
    pub pin: String,
    pub departure: bool,
    pub arrival: bool,
}

impl Default for Safety {
    fn default() -> Self {
        Self { radius: 35, delay: 1, pin: "1234".into(), departure: false, arrival: false }
    }
}

#[derive(Clone, PartialEq, Default, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Consent {
    pub location: bool,
    pub photos: bool,
    pub emergency: bool,
    pub signature: String,
    pub date: String,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub profile: Profile,
    pub pharmacies: Vec<Pharmacy>,
    pub usual: String,
    pub contacts: Contacts,
    pub safety: Safety,
    pub consent: Consent,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            profile: Profile::default(),
            pharmacies: vec![Pharmacy {
                id: "example".into(),
                name: "Farmacia de ejemplo".into(),
                address: "Calle del Olmo, 12".into(),
                hours: "Lun–vie · 9:00–19:00".into(),
                pharmacist: "Elena".into(),
            }],
            usual: "example".into(),
            contacts: Contacts::default(),
            safety: Safety::default(),
            consent: Consent::default(),
        }
    }
}
