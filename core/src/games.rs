//! Finding the same game on each site. Twitch and Kick name some games differently, and YouTube
//! only takes a broad category from apps.
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
#[serde(default)]
pub struct Game {
    pub id: String,
    pub name: String,
    pub art: String,
}

/// Names that mean the same game, written the way `norm` leaves them.
const SAME: &[&[&str]] = &[
    &["counterstrike", "counterstrike2", "cs2"],
    &["grandtheftautov", "grandtheftauto5", "gtav", "gta5"],
    &["callofdutywarzone", "warzone"],
    &["leagueoflegends", "lol"],
    &["playerunknownsbattlegrounds", "pubgbattlegrounds", "pubg"],
    &["tomclancysrainbowsixsiege", "rainbowsixsiege", "tomclancysrainbowsixsiegex", "rainbowsixsiegex"],
    &["overwatch", "overwatch2"],
    &["softwareandgamedevelopment", "softwaredevelopment"],
    &["teamfighttactics", "tft"],
];
/// What to also search for when a site doesn't know the first name.
const TRY: &[(&str, &str)] = &[
    ("counterstrike", "Counter-Strike 2"), ("counterstrike2", "Counter-Strike"), ("cs2", "Counter-Strike"),
    ("overwatch2", "Overwatch"), ("overwatch", "Overwatch 2"),
    ("callofdutywarzone", "Warzone"), ("warzone", "Call of Duty: Warzone"),
    ("pubgbattlegrounds", "PUBG"), ("pubg", "PUBG: BATTLEGROUNDS"),
    ("tomclancysrainbowsixsiege", "Rainbow Six Siege"), ("tomclancysrainbowsixsiegex", "Rainbow Six Siege"), ("rainbowsixsiege", "Tom Clancy's Rainbow Six Siege"),
];

fn norm(s: &str) -> String {
    let mut depth = 0;
    let plain: String = s.replace('&', "and").chars().filter(|c| {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            _ => return depth <= 0,
        }
        false
    }).collect();
    let n: String = plain.to_lowercase().chars().filter(|c| c.is_alphanumeric()).collect();
    // A name that's only symbols or brackets still has to equal itself
    if n.is_empty() { s.trim().to_lowercase() } else { n }
}
pub fn same(a: &str, b: &str) -> bool {
    let (a, b) = (norm(a), norm(b));
    a == b || SAME.iter().any(|g| g.contains(&a.as_str()) && g.contains(&b.as_str()))
}
/// The one that's certainly the same game. The exact name wins over another name for it.
pub fn best<'a>(name: &str, l: &'a [Game]) -> Option<&'a Game> {
    let n = norm(name);
    l.iter().find(|g| norm(&g.name) == n).or_else(|| l.iter().find(|g| same(name, &g.name)))
}
pub fn searches(name: &str) -> Vec<String> {
    let n = norm(name);
    let mut v = vec![name.trim().to_string()];
    // Without what's in brackets, which sites often leave out
    let short = name.split(['(', '[']).next().unwrap_or("").trim();
    if !short.is_empty() && short != v[0] {
        v.push(short.into());
    }
    v.extend(TRY.iter().filter(|t| t.0 == n).map(|t| t.1.to_string()));
    v
}

/// YouTube's category number and its name.
pub fn youtube(name: &str) -> (&'static str, &'static str) {
    match norm(name).as_str() {
        "justchatting" | "irl" | "talkshowsandpodcasts" | "asmr" | "poolshottubsandbeaches" => ("22", "People & Blogs"),
        "music" | "djs" => ("10", "Music"),
        "sports" | "fitnessandhealth" => ("17", "Sports"),
        "art" | "makersandcrafting" | "beautyandbodyart" => ("26", "Howto & Style"),
        "softwareandgamedevelopment" | "scienceandtechnology" | "softwaredevelopment" => ("28", "Science & Technology"),
        "travelandoutdoors" => ("19", "Travel & Events"),
        "animalsaquariumsandzoos" => ("15", "Pets & Animals"),
        "politics" => ("25", "News & Politics"),
        _ => ("20", "Gaming"),
    }
}

/// One site's answer for a game: the match when it's certain, and others to pick from.
pub fn answer(name: &str, found: Vec<Game>) -> Value {
    json!({ "hit": best(name, &found), "l": found.into_iter().take(12).collect::<Vec<_>>() })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn g(n: &[&str]) -> Vec<Game> {
        n.iter().enumerate().map(|(i, n)| Game { id: i.to_string(), name: n.to_string(), art: String::new() }).collect()
    }
    #[test]
    fn finds_the_same_game() {
        let hit = |n: &str, l: &[&str]| best(n, &g(l)).map(|g| g.name.clone());
        assert_eq!(hit("Counter-Strike", &["Counter-Strike: Source", "Counter-Strike 2"]).unwrap(), "Counter-Strike 2");
        assert_eq!(hit("Counter-Strike", &["Counter-Strike 2", "Counter-Strike"]).unwrap(), "Counter-Strike");
        assert_eq!(hit("Grand Theft Auto V", &["Grand Theft Auto V (GTA)"]).unwrap(), "Grand Theft Auto V (GTA)");
        assert_eq!(hit("VALORANT", &["Valorant"]).unwrap(), "Valorant");
        assert_eq!(hit("Dungeons & Dragons", &["Dungeons and Dragons"]).unwrap(), "Dungeons and Dragons");
        // Near, but not the same game: never picked by itself
        for (a, b) in [("Dark Souls II", "Dark Souls III"), ("Minecraft", "Minecraft Dungeons"), ("Counter-Strike", "Counter-Strike: Global Offensive"), ("Diablo IV", "Diablo"), ("ポケモン", "ゼルダ"), ("???", "!!!")] {
            assert!(hit(a, &[b]).is_none(), "{a} {b}");
        }
        assert_eq!(searches("Counter-Strike"), ["Counter-Strike", "Counter-Strike 2"]);
        assert_eq!(searches("Grand Theft Auto V (GTA)"), ["Grand Theft Auto V (GTA)", "Grand Theft Auto V"]);
        assert_eq!((youtube("Counter-Strike").0, youtube("Just Chatting").0), ("20", "22"));
    }
}
