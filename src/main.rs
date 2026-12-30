use std::fmt;
use rand;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Suit {
    Spades,
    Clubs,
    Diamonds,
    Hearts
}

impl fmt::Display for Suit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Suit::Spades => write!(f, "♠"),
            Suit::Hearts => write!(f, "♥"),
            Suit::Diamonds => write!(f, "♦"),
            Suit::Clubs => write!(f, "♣")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Face {
    Ace,
    King,
    Queen,
    Jack
}

impl fmt::Display for Face {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Face::Jack => write!(f, "J"),
            Face::Queen => write!(f, "Q"),
            Face::King => write!(f, "K"),
            Face::Ace => write!(f, "A")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Card {
    Normal {
        number: u8,
        suit: Suit
    },
    Face {
        face: Face,
        suit: Suit
    }
}

impl fmt::Display for Card {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Card::Normal { number, suit } => {
                write!(f, "{number}{suit}")
            },
            Card::Face { face, suit } => {
                write!(f, "{face}{suit}")
            }
        }
    }
}

impl Card {
    fn matches(&self, card: &Card) -> bool {
        match (self, card) {
            (Card::Face { face: face_a, suit: suit_a },
                Card::Face { face: face_b, suit: suit_b }) => {
                    if *face_a == *face_b {
                        true
                    } else if *suit_a == *suit_b {
                        true
                    } else {
                        false
                    }
                },
            (Card::Normal { number: _, suit: suit_a },
                Card::Face { face: _, suit: suit_b }) => {
                    if *suit_a == *suit_b {
                        true
                    } else {
                        false
                    }
                },
            (Card::Face { face: _, suit: suit_a },
                Card::Normal { number: _, suit: suit_b }) => {
                    if *suit_a == *suit_b {
                        true
                    } else {
                        false
                    }
                },
            (Card::Normal { number: number_a, suit: suit_a },
                Card::Normal { number: number_b, suit: suit_b }) => {
                    if *number_a == *number_b {
                        true
                    } else if *suit_a == *suit_b {
                        true
                    } else {
                        false
                    }
                }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Deck {
    cards: Vec<Card>
}

impl Default for Deck {
    fn default() -> Self {
        let mut cards = Vec::new();
        for suit in [Suit::Clubs, Suit::Hearts, Suit::Diamonds, Suit::Spades] {
            for number in 2..11 {
                cards.push(Card::Normal { number, suit});
            }
            for face in [Face::Jack, Face::Queen, Face::King, Face::Ace] {
                cards.push(Card::Face { face, suit });
            }
        }
        Deck { cards: cards }
    }
}

impl Deck {
    fn shuffle(&mut self) {
        for a in 0..51 {
            let b = rand::random_range(0..(51-a));
            self.cards.swap(a, b);
        }
    }

    fn test(&self) -> bool {
        let mut dummy = self.clone();
        let mut cursor = 2_usize;
        loop {
            if cursor < 2 {
                cursor = 2
            }
            if cursor == dummy.cards.len() {
                return false;
            }
            if dummy.cards[cursor].matches(&dummy.cards[cursor-2]) {
                dummy.cards.remove(cursor-2);
                cursor -= 2;
                if dummy.cards.len() < 3 {
                    if dummy.cards[0].matches(&dummy.cards[1]) {
                        return true;
                    } else {
                        return false;
                    }
                }
            } else {
                cursor += 1;
            }
        }
    }
}

impl fmt::Display for Deck {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut s = String::new();
        for card in &self.cards {
           s.push_str(format!("{card} ").as_str());
        }
        write!(f, "{s}")
    }
}

fn main() {
    let mut deck = Deck::default();
    let mut total = 0;
    let mut solved = 0;
    loop {
        total += 1;
        deck.shuffle();
        if deck.test() {
            solved += 1;
            println!("{solved}/{total}");
        }
    }
}
