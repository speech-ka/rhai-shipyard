use quicksilver::Quicksilver;
use shipyard::Component;

#[derive(Component, Default, Quicksilver)]
pub struct Name {
    pub name: String,
}

#[derive(Component, Default, Quicksilver)]
pub struct Health {
    pub hp: i32,
    pub max: i32,
}

#[derive(Component, Default, Quicksilver)]
pub struct Position {
    pub x: f32,
    pub y: f32,
}

#[derive(Component, Default, Quicksilver)]
pub struct VeryLongComponentNameWithAGreatLengthAndLotsOfCharacters {
    pub foobar: Option<bool>,
}