pub(crate) const LOCALES: &[&str] = &[
    "en", "ar", "az", "be", "bg", "bn", "bs", "ca", "cs", "da", "de", "el", "es", "et", "fi",
    "fil", "fo", "fr", "ga", "hi", "hr", "hu", "hy", "is", "it", "ja", "ka", "ko", "lb", "lt",
    "lv", "mk", "mn", "mt", "nl", "no", "pl", "pt", "rm", "ro", "ru", "sk", "sl", "sq", "sr", "sv",
    "tr", "uk", "vi", "zh",
];

pub(crate) const KEYS: &[&str] = &[
    "SettingsTitle",
    "DarkModeLabel",
    "AppTitle",
    "ChoreographyAuthorPlaceholder",
    "ChoreographyCommentPlaceholder",
    "ChoreographyDescriptionPlaceholder",
    "ChoreographyDisplayTitle",
    "ChoreographyDrawPathFromLabel",
    "ChoreographyDrawPathToLabel",
    "ChoreographyFloorBackLabel",
    "ChoreographyFloorColorLabel",
    "ChoreographyFloorFrontLabel",
    "ChoreographyFloorLeftLabel",
    "ChoreographyFloorRightLabel",
    "ChoreographyFloorTitle",
    "FloorPlacementTitle",
    "FloorPlacementHint",
    "FloorPlacementRemainingPrefix",
    "ChoreographyGridLinesLabel",
    "ChoreographySnapToGridLabel",
    "ChoreographyGridSizeLabel",
    "ChoreographyNamePlaceholder",
    "ChoreographyPositionsAtSideLabel",
    "ChoreographySectionTitle",
    "ChoreographyShowTimestampsLabel",
    "ChoreographyShowLegendLabel",
    "ChoreographySubtitlePlaceholder",
    "ChoreographyTransparencyLabel",
    "DeleteSceneDialogTitle",
    "DeleteSceneDialogMessage",
    "DeleteSceneDialogDefaultName",
    "DeleteSceneDialogYes",
    "DeleteSceneDialogNo",
    "CopyScenePositionsDialogTitle",
    "CopyScenePositionsDialogMessage",
    "CopyScenePositionsDialogConfirm",
    "CopyScenePositionsDialogCancel",
    "ChoreographyVariationPlaceholder",
    "SceneSectionTitle",
    "SceneNameLabel",
    "SceneTextLabel",
    "SceneFixedPositionsLabel",
    "SceneTimestampLabel",
    "SceneColorLabel",
    "FileSaveAs",
    "FileOpenFailed",
    "FileSaveFailed",
    "FileArchiveLabel",
    "OpenMusicLabel",
    "OpenFloorPlanLabel",
    "ModeLabel",
    "ModeView",
    "ModeMove",
    "ModeRotateAroundCenter",
    "ModeRotateAroundDancer",
    "ModeScale",
    "ModeBodyOrientation",
    "ModeHeadPosition",
    "OrientationGestureHint",
    "ModeMovementSpline",
    "SplineGestureHint",
    "SearchPlaceholder",
    "SceneTimestampMinutesLabel",
    "SceneTimestampSecondsLabel",
    "SceneTimestampMillisecondsLabel",
    "CommonCancel",
    "CommonOk",
    "DancerColorLabel",
    "DancerIconLabel",
    "DancerNameLabel",
    "DancerNamePlaceholder",
    "DancerPreviewLabel",
    "DancerRoleLabel",
    "DancerShortcutLabel",
    "DancerShortcutPlaceholder",
    "DancerTitle",
    "DancerSwapSectionTitle",
    "DancerSwapFromLabel",
    "DancerSwapToLabel",
    "DancerSwapButton",
    "DancerSwapDialogTitle",
    "DancerSwapDialogMessage",
    "DancerSwapDialogConfirm",
    "DancerSwapDialogCancel",
    "DancersTitle",
    "ColorAmber",
    "ColorBlue",
    "ColorBlueGrey",
    "ColorBrown",
    "ColorCyan",
    "ColorDeepOrange",
    "ColorDeepPurple",
    "ColorGray",
    "ColorGreen",
    "ColorIndigo",
    "ColorLightGreen",
    "ColorLime",
    "ColorOrange",
    "ColorPink",
    "ColorPurple",
    "ColorRed",
    "ColorTeal",
    "ColorYellow",
];

pub(crate) const ICON_NAMES: &[&str] = &[
    "IconAlien",
    "IconAngelBlack",
    "IconAngelFemaleBlack",
    "IconAngelFemale",
    "IconAngel",
    "IconAstronaut",
    "IconBallplayerBlack",
    "IconBallplayer",
    "IconBanker",
    "IconBart",
    "IconBatman",
    "IconBeachLifeguardFemale",
    "IconBeachLifeguard",
    "IconBender",
    "IconBishop",
    "IconBlondy",
    "IconBoxerBlack",
    "IconBoxer",
    "IconBuddhist",
    "IconC3po",
    "IconCatwomen",
    "IconChiefBlack",
    "IconChiefFemaleBlack",
    "IconChiefFemale",
    "IconChief",
    "IconClown",
    "IconCookBlack",
    "IconCookFemaleBlack",
    "IconCookFemale",
    "IconCook",
    "IconCowboyFemale",
    "IconCowboy",
    "IconCrabs",
    "IconDarthVader",
    "IconDeath",
    "IconDetectiveGray",
    "IconDetective",
    "IconDevil",
    "IconDiver",
    "IconDracula",
    "IconEgyptianFemale",
    "IconEgyptian",
    "IconEmo",
    "IconEmotionAdore",
    "IconEmotionAfterBoom",
    "IconEmotionAh",
    "IconEmotionAlien",
    "IconEmotionAmazing",
    "IconEmotionAngel",
    "IconEmotionAnger",
    "IconEmotionAngry",
    "IconEmotionAqua",
    "IconEmotionBaby",
    "IconEmotionBadEgg",
    "IconEmotionBadSmelly",
    "IconEmotionBaffle",
    "IconEmotionBatman",
    "IconEmotionBeatBrick",
    "IconEmotionBeaten",
    "IconEmotionBigsmile",
    "IconEmotionBlind",
    "IconEmotionBloody",
    "IconEmotionBlowCurrent",
    "IconEmotionBoo",
    "IconEmotionBrains",
    "IconEmotionBubblegum",
    "IconEmotionBully",
    "IconEmotionBurnJossStick",
    "IconEmotionBurnt",
    "IconEmotionByeBye",
    "IconEmotionChinese",
    "IconEmotionChupachups",
    "IconEmotionClown",
    "IconEmotionCold",
    "IconEmotionConfident",
    "IconEmotionConfuse",
    "IconEmotionConvict",
    "IconEmotionCool",
    "IconEmotionCrazyRabbit",
    "IconEmotionCrazy",
    "IconEmotionCry",
    "IconEmotionCyclops",
    "IconEmotionDaddyCool",
    "IconEmotionDarthWader",
    "IconEmotionDavidBlaine",
    "IconEmotionDead",
    "IconEmotionDetective",
    "IconEmotionDevil",
    "IconEmotionDiver",
    "IconEmotionDoubt",
    "IconEmotionDoze",
    "IconEmotionDraw",
    "IconEmotionDribble",
    "IconEmotionDrink",
    "IconEmotionDrunkard",
    "IconEmotionEvilgrin",
    "IconEmotionEvolution",
    "IconEmotionExciting",
    "IconEmotionEye",
    "IconEmotionEyesDroped",
    "IconEmotionFaceMonkey",
    "IconEmotionFacePanda",
    "IconEmotionFan",
    "IconEmotionFire",
    "IconEmotionFlowerDead",
    "IconEmotionFranken",
    "IconEmotionFreak",
    "IconEmotionFrost",
    "IconEmotionGangs",
    "IconEmotionGear",
    "IconEmotionGhost",
    "IconEmotionGirl",
    "IconEmotionGo",
    "IconEmotionGourmand",
    "IconEmotionGradGreen",
    "IconEmotionGradRed",
    "IconEmotionGradYellow",
    "IconEmotionGreedy",
    "IconEmotionGrin",
    "IconEmotionHaha",
    "IconEmotionHandFlower",
    "IconEmotionHappy",
    "IconEmotionHarryPotter",
    "IconEmotionHatched",
    "IconEmotionHidden",
    "IconEmotionHitler",
    "IconEmotionHorror",
    "IconEmotionHot",
    "IconEmotionHungry",
    "IconEmotionHypnotized",
    "IconEmotionInjured",
    "IconEmotionJapan",
    "IconEmotionJason",
    "IconEmotionJuggler",
    "IconEmotionKiddy",
    "IconEmotionKiss",
    "IconEmotionKissed",
    "IconEmotionKnight",
    "IconEmotionLol",
    "IconEmotionLollipops",
    "IconEmotionLove",
    "IconEmotionMad",
    "IconEmotionMahPlaylist",
    "IconEmotionMatrix",
    "IconEmotionMeaw",
    "IconEmotionMedic",
    "IconEmotionMisdoubt",
    "IconEmotionMoney",
    "IconEmotionMummy",
    "IconEmotionMusician",
    "IconEmotionNerd",
    "IconEmotionNinja",
    "IconEmotionNomNom",
    "IconEmotionNosePick",
    "IconEmotionNosebleed",
    "IconEmotionOddball",
    "IconEmotionOps",
    "IconEmotionParty",
    "IconEmotionPatient",
    "IconEmotionPirate",
    "IconEmotionPumpkin",
    "IconEmotionPunk",
    "IconEmotionQuestion",
    "IconEmotionRap",
    "IconEmotionRazz",
    "IconEmotionReading",
    "IconEmotionRed",
    "IconEmotionRocknroll",
    "IconEmotionSad",
    "IconEmotionShame",
    "IconEmotionShave",
    "IconEmotionShocked",
    "IconEmotionSick",
    "IconEmotionSilent",
    "IconEmotionSkull",
    "IconEmotionSleep",
    "IconEmotionSmile",
    "IconEmotionSmokesGrass",
    "IconEmotionSnooty",
    "IconEmotionSpeaking",
    "IconEmotionSpiderman",
    "IconEmotionSpy",
    "IconEmotionStar",
    "IconEmotionStillDreaming",
    "IconEmotionStink",
    "IconEmotionStruggle",
    "IconEmotionStupid",
    "IconEmotionSuperman",
    "IconEmotionSuprised",
    "IconEmotionSure",
    "IconEmotionSurrender",
    "IconEmotionSweat",
    "IconEmotionTerminator",
    "IconEmotionTire",
    "IconEmotionTomato",
    "IconEmotionTongue",
    "IconEmotionTooSad",
    "IconEmotionUmbrella",
    "IconEmotionUnbelievable",
    "IconEmotionUnhappyVery",
    "IconEmotionUnhappy",
    "IconEmotionUnshaven",
    "IconEmotionVampire",
    "IconEmotionVictory",
    "IconEmotionViking",
    "IconEmotionWaaaht",
    "IconEmotionWaii",
    "IconEmotionWatermelon",
    "IconEmotionWhat",
    "IconEmotionWhew",
    "IconEmotionWhist",
    "IconEmotionWink",
    "IconEmotionYuush",
    "IconEmotionZedz",
    "IconEmotionZingy",
    "IconEskimoFemale",
    "IconEskimo",
    "IconFemale",
    "IconFirefighterBlack",
    "IconFirefighter",
    "IconFreddy",
    "IconGeisha",
    "IconGladiator",
    "IconGomer",
    "IconGoth",
    "IconGray",
    "IconGreen",
    "IconHalk",
    "IconHendrix",
    "IconImprisonedBlack",
    "IconImprisonedFemaleBlack",
    "IconImprisonedFemale",
    "IconImprisoned",
    "IconIndianFemale",
    "IconIndian",
    "IconIronman",
    "IconJason",
    "IconJawa",
    "IconJester",
    "IconJew",
    "IconJudgeBlack",
    "IconJudge",
    "IconKingBlack",
    "IconKing",
    "IconKnight",
    "IconLeprechaun",
    "IconLisa",
    "IconMaid",
    "IconMedicalBlack",
    "IconMedicalFemaleBlack",
    "IconMedicalFemale",
    "IconMedical",
    "IconMexican",
    "IconMuslimFemale",
    "IconMuslim",
    "IconNinja",
    "IconNudeBlack",
    "IconNudeFemaleBlack",
    "IconNudeFemale",
    "IconNude",
    "IconNunBlack",
    "IconNun",
    "IconOfficerBlack",
    "IconOfficer",
    "IconOldmanBlack",
    "IconOldman",
    "IconOldwomanBlack",
    "IconOldwoman",
    "IconOrange",
    "IconPatrick",
    "IconPilotCivil",
    "IconPilot",
    "IconPirate",
    "IconPlankton",
    "IconPoliceEngland",
    "IconPoliceFemaleBlack",
    "IconPoliceFemale",
    "IconPoliceman",
    "IconPoliceman2",
    "IconPriestBlack",
    "IconPriest",
    "IconPumpkin",
    "IconQueenBlack",
    "IconQueen",
    "IconR2d2",
    "IconRacer",
    "IconRambo",
    "IconRed",
    "IconRedskin",
    "IconRobocop",
    "IconSailorBlack",
    "IconSailor",
    "IconSamurai",
    "IconScream",
    "IconSilhouette",
    "IconSoldier",
    "IconSpiderman",
    "IconSpongeBob",
    "IconSquidward",
    "IconStewardessBlack",
    "IconStewardess",
    "IconStriperBlack",
    "IconStriper",
    "IconStudentBlack",
    "IconStudentFemaleBlack",
    "IconStudentFemale",
    "IconStudent",
    "IconSuit",
    "IconSuperman",
    "IconSwimmerBlack",
    "IconSwimmerFemale",
    "IconSwimmer",
    "IconTrooperCaptain",
    "IconTrooper",
    "IconVietnameseFemale",
    "IconVietnamese",
    "IconVikingFemale",
    "IconViking",
    "IconWaiterFemaleBlack",
    "IconWaiterFemale",
    "IconWaiter",
    "IconWicket",
    "IconYoda",
    "IconZorro",
];

pub(crate) fn locale_toml(locale: &str) -> Option<&'static str> {
    match locale {
        "en" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/en.toml"
        ))),
        "ar" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ar.toml"
        ))),
        "az" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/az.toml"
        ))),
        "be" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/be.toml"
        ))),
        "bg" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/bg.toml"
        ))),
        "bn" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/bn.toml"
        ))),
        "bs" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/bs.toml"
        ))),
        "ca" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ca.toml"
        ))),
        "cs" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/cs.toml"
        ))),
        "da" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/da.toml"
        ))),
        "de" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/de.toml"
        ))),
        "el" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/el.toml"
        ))),
        "es" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/es.toml"
        ))),
        "et" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/et.toml"
        ))),
        "fi" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/fi.toml"
        ))),
        "fil" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/fil.toml"
        ))),
        "fo" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/fo.toml"
        ))),
        "fr" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/fr.toml"
        ))),
        "ga" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ga.toml"
        ))),
        "hi" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/hi.toml"
        ))),
        "hr" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/hr.toml"
        ))),
        "hu" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/hu.toml"
        ))),
        "hy" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/hy.toml"
        ))),
        "is" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/is.toml"
        ))),
        "it" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/it.toml"
        ))),
        "ja" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ja.toml"
        ))),
        "ka" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ka.toml"
        ))),
        "ko" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ko.toml"
        ))),
        "lb" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/lb.toml"
        ))),
        "lt" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/lt.toml"
        ))),
        "lv" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/lv.toml"
        ))),
        "mk" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/mk.toml"
        ))),
        "mn" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/mn.toml"
        ))),
        "mt" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/mt.toml"
        ))),
        "nl" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/nl.toml"
        ))),
        "no" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/no.toml"
        ))),
        "pl" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/pl.toml"
        ))),
        "pt" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/pt.toml"
        ))),
        "rm" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/rm.toml"
        ))),
        "ro" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ro.toml"
        ))),
        "ru" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/ru.toml"
        ))),
        "sk" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/sk.toml"
        ))),
        "sl" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/sl.toml"
        ))),
        "sq" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/sq.toml"
        ))),
        "sr" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/sr.toml"
        ))),
        "sv" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/sv.toml"
        ))),
        "tr" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/tr.toml"
        ))),
        "uk" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/uk.toml"
        ))),
        "vi" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/vi.toml"
        ))),
        "zh" => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/i18n/zh.toml"
        ))),
        _ => None,
    }
}

pub(crate) fn icon_bytes(name: &str) -> Option<&'static [u8]> {
    match name {
        "IconAlien" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/alien.png"
        ))),
        "IconAngelBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/angel_black.png"
        ))),
        "IconAngelFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/angel_female_black.png"
        ))),
        "IconAngelFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/angel_female.png"
        ))),
        "IconAngel" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/angel.png"
        ))),
        "IconAstronaut" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/astronaut.png"
        ))),
        "IconBallplayerBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/ballplayer_black.png"
        ))),
        "IconBallplayer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/ballplayer.png"
        ))),
        "IconBanker" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/banker.png"
        ))),
        "IconBart" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/bart.png"
        ))),
        "IconBatman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/batman.png"
        ))),
        "IconBeachLifeguardFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/beach_lifeguard_female.png"
        ))),
        "IconBeachLifeguard" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/beach_lifeguard.png"
        ))),
        "IconBender" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/bender.png"
        ))),
        "IconBishop" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/bishop.png"
        ))),
        "IconBlondy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/blondy.png"
        ))),
        "IconBoxerBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/boxer_black.png"
        ))),
        "IconBoxer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/boxer.png"
        ))),
        "IconBuddhist" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/buddhist.png"
        ))),
        "IconC3po" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/c3po.png"
        ))),
        "IconCatwomen" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/catwomen.png"
        ))),
        "IconChiefBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/chief_black.png"
        ))),
        "IconChiefFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/chief_female_black.png"
        ))),
        "IconChiefFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/chief_female.png"
        ))),
        "IconChief" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/chief.png"
        ))),
        "IconClown" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/clown.png"
        ))),
        "IconCookBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cook_black.png"
        ))),
        "IconCookFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cook_female_black.png"
        ))),
        "IconCookFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cook_female.png"
        ))),
        "IconCook" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cook.png"
        ))),
        "IconCowboyFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cowboy_female.png"
        ))),
        "IconCowboy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/cowboy.png"
        ))),
        "IconCrabs" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/crabs.png"
        ))),
        "IconDarthVader" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/darth_vader.png"
        ))),
        "IconDeath" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/death.png"
        ))),
        "IconDetectiveGray" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/detective_gray.png"
        ))),
        "IconDetective" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/detective.png"
        ))),
        "IconDevil" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/devil.png"
        ))),
        "IconDiver" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/diver.png"
        ))),
        "IconDracula" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/dracula.png"
        ))),
        "IconEgyptianFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/egyptian_female.png"
        ))),
        "IconEgyptian" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/egyptian.png"
        ))),
        "IconEmo" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emo.png"
        ))),
        "IconEmotionAdore" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_adore.png"
        ))),
        "IconEmotionAfterBoom" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_after_boom.png"
        ))),
        "IconEmotionAh" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_ah.png"
        ))),
        "IconEmotionAlien" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_alien.png"
        ))),
        "IconEmotionAmazing" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_amazing.png"
        ))),
        "IconEmotionAngel" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_angel.png"
        ))),
        "IconEmotionAnger" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_anger.png"
        ))),
        "IconEmotionAngry" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_angry.png"
        ))),
        "IconEmotionAqua" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_aqua.png"
        ))),
        "IconEmotionBaby" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_baby.png"
        ))),
        "IconEmotionBadEgg" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bad_egg.png"
        ))),
        "IconEmotionBadSmelly" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bad_smelly.png"
        ))),
        "IconEmotionBaffle" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_baffle.png"
        ))),
        "IconEmotionBatman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_batman.png"
        ))),
        "IconEmotionBeatBrick" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_beat_brick.png"
        ))),
        "IconEmotionBeaten" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_beaten.png"
        ))),
        "IconEmotionBigsmile" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bigsmile.png"
        ))),
        "IconEmotionBlind" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_blind.png"
        ))),
        "IconEmotionBloody" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bloody.png"
        ))),
        "IconEmotionBlowCurrent" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_blow_current.png"
        ))),
        "IconEmotionBoo" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_boo.png"
        ))),
        "IconEmotionBrains" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_brains.png"
        ))),
        "IconEmotionBubblegum" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bubblegum.png"
        ))),
        "IconEmotionBully" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bully.png"
        ))),
        "IconEmotionBurnJossStick" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_burn_joss_stick.png"
        ))),
        "IconEmotionBurnt" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_burnt.png"
        ))),
        "IconEmotionByeBye" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_bye_bye.png"
        ))),
        "IconEmotionChinese" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_chinese.png"
        ))),
        "IconEmotionChupachups" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_chupachups.png"
        ))),
        "IconEmotionClown" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_clown.png"
        ))),
        "IconEmotionCold" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_cold.png"
        ))),
        "IconEmotionConfident" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_confident.png"
        ))),
        "IconEmotionConfuse" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_confuse.png"
        ))),
        "IconEmotionConvict" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_convict.png"
        ))),
        "IconEmotionCool" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_cool.png"
        ))),
        "IconEmotionCrazyRabbit" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_crazy_rabbit.png"
        ))),
        "IconEmotionCrazy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_crazy.png"
        ))),
        "IconEmotionCry" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_cry.png"
        ))),
        "IconEmotionCyclops" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_cyclops.png"
        ))),
        "IconEmotionDaddyCool" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_daddy_cool.png"
        ))),
        "IconEmotionDarthWader" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_darth_wader.png"
        ))),
        "IconEmotionDavidBlaine" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_david_blaine.png"
        ))),
        "IconEmotionDead" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_dead.png"
        ))),
        "IconEmotionDetective" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_detective.png"
        ))),
        "IconEmotionDevil" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_devil.png"
        ))),
        "IconEmotionDiver" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_diver.png"
        ))),
        "IconEmotionDoubt" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_doubt.png"
        ))),
        "IconEmotionDoze" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_doze.png"
        ))),
        "IconEmotionDraw" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_draw.png"
        ))),
        "IconEmotionDribble" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_dribble.png"
        ))),
        "IconEmotionDrink" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_drink.png"
        ))),
        "IconEmotionDrunkard" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_drunkard.png"
        ))),
        "IconEmotionEvilgrin" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_evilgrin.png"
        ))),
        "IconEmotionEvolution" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_evolution.png"
        ))),
        "IconEmotionExciting" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_exciting.png"
        ))),
        "IconEmotionEye" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_eye.png"
        ))),
        "IconEmotionEyesDroped" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_eyes_droped.png"
        ))),
        "IconEmotionFaceMonkey" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_face_monkey.png"
        ))),
        "IconEmotionFacePanda" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_face_panda.png"
        ))),
        "IconEmotionFan" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_fan.png"
        ))),
        "IconEmotionFire" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_fire.png"
        ))),
        "IconEmotionFlowerDead" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_flower_dead.png"
        ))),
        "IconEmotionFranken" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_franken.png"
        ))),
        "IconEmotionFreak" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_freak.png"
        ))),
        "IconEmotionFrost" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_frost.png"
        ))),
        "IconEmotionGangs" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_gangs.png"
        ))),
        "IconEmotionGear" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_gear.png"
        ))),
        "IconEmotionGhost" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_ghost.png"
        ))),
        "IconEmotionGirl" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_girl.png"
        ))),
        "IconEmotionGo" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_go.png"
        ))),
        "IconEmotionGourmand" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_gourmand.png"
        ))),
        "IconEmotionGradGreen" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_grad_green.png"
        ))),
        "IconEmotionGradRed" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_grad_red.png"
        ))),
        "IconEmotionGradYellow" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_grad_yellow.png"
        ))),
        "IconEmotionGreedy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_greedy.png"
        ))),
        "IconEmotionGrin" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_grin.png"
        ))),
        "IconEmotionHaha" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_haha.png"
        ))),
        "IconEmotionHandFlower" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hand_flower.png"
        ))),
        "IconEmotionHappy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_happy.png"
        ))),
        "IconEmotionHarryPotter" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_harry_potter.png"
        ))),
        "IconEmotionHatched" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hatched.png"
        ))),
        "IconEmotionHidden" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hidden.png"
        ))),
        "IconEmotionHitler" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hitler.png"
        ))),
        "IconEmotionHorror" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_horror.png"
        ))),
        "IconEmotionHot" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hot.png"
        ))),
        "IconEmotionHungry" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hungry.png"
        ))),
        "IconEmotionHypnotized" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_hypnotized.png"
        ))),
        "IconEmotionInjured" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_injured.png"
        ))),
        "IconEmotionJapan" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_japan.png"
        ))),
        "IconEmotionJason" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_jason.png"
        ))),
        "IconEmotionJuggler" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_juggler.png"
        ))),
        "IconEmotionKiddy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_kiddy.png"
        ))),
        "IconEmotionKiss" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_kiss.png"
        ))),
        "IconEmotionKissed" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_kissed.png"
        ))),
        "IconEmotionKnight" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_knight.png"
        ))),
        "IconEmotionLol" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_lol.png"
        ))),
        "IconEmotionLollipops" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_lollipops.png"
        ))),
        "IconEmotionLove" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_love.png"
        ))),
        "IconEmotionMad" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_mad.png"
        ))),
        "IconEmotionMahPlaylist" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_mah_playlist.png"
        ))),
        "IconEmotionMatrix" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_matrix.png"
        ))),
        "IconEmotionMeaw" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_meaw.png"
        ))),
        "IconEmotionMedic" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_medic.png"
        ))),
        "IconEmotionMisdoubt" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_misdoubt.png"
        ))),
        "IconEmotionMoney" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_money.png"
        ))),
        "IconEmotionMummy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_mummy.png"
        ))),
        "IconEmotionMusician" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_musician.png"
        ))),
        "IconEmotionNerd" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_nerd.png"
        ))),
        "IconEmotionNinja" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_ninja.png"
        ))),
        "IconEmotionNomNom" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_nom_nom.png"
        ))),
        "IconEmotionNosePick" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_nose_pick.png"
        ))),
        "IconEmotionNosebleed" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_nosebleed.png"
        ))),
        "IconEmotionOddball" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_oddball.png"
        ))),
        "IconEmotionOps" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_ops.png"
        ))),
        "IconEmotionParty" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_party.png"
        ))),
        "IconEmotionPatient" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_patient.png"
        ))),
        "IconEmotionPirate" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_pirate.png"
        ))),
        "IconEmotionPumpkin" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_pumpkin.png"
        ))),
        "IconEmotionPunk" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_punk.png"
        ))),
        "IconEmotionQuestion" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_question.png"
        ))),
        "IconEmotionRap" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_rap.png"
        ))),
        "IconEmotionRazz" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_razz.png"
        ))),
        "IconEmotionReading" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_reading.png"
        ))),
        "IconEmotionRed" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_red.png"
        ))),
        "IconEmotionRocknroll" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_rocknroll.png"
        ))),
        "IconEmotionSad" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_sad.png"
        ))),
        "IconEmotionShame" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_shame.png"
        ))),
        "IconEmotionShave" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_shave.png"
        ))),
        "IconEmotionShocked" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_shocked.png"
        ))),
        "IconEmotionSick" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_sick.png"
        ))),
        "IconEmotionSilent" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_silent.png"
        ))),
        "IconEmotionSkull" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_skull.png"
        ))),
        "IconEmotionSleep" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_sleep.png"
        ))),
        "IconEmotionSmile" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_smile.png"
        ))),
        "IconEmotionSmokesGrass" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_smokes_grass.png"
        ))),
        "IconEmotionSnooty" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_snooty.png"
        ))),
        "IconEmotionSpeaking" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_speaking.png"
        ))),
        "IconEmotionSpiderman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_spiderman.png"
        ))),
        "IconEmotionSpy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_spy.png"
        ))),
        "IconEmotionStar" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_star.png"
        ))),
        "IconEmotionStillDreaming" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_still_dreaming.png"
        ))),
        "IconEmotionStink" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_stink.png"
        ))),
        "IconEmotionStruggle" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_struggle.png"
        ))),
        "IconEmotionStupid" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_stupid.png"
        ))),
        "IconEmotionSuperman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_superman.png"
        ))),
        "IconEmotionSuprised" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_suprised.png"
        ))),
        "IconEmotionSure" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_sure.png"
        ))),
        "IconEmotionSurrender" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_surrender.png"
        ))),
        "IconEmotionSweat" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_sweat.png"
        ))),
        "IconEmotionTerminator" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_terminator.png"
        ))),
        "IconEmotionTire" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_tire.png"
        ))),
        "IconEmotionTomato" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_tomato.png"
        ))),
        "IconEmotionTongue" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_tongue.png"
        ))),
        "IconEmotionTooSad" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_too_sad.png"
        ))),
        "IconEmotionUmbrella" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_umbrella.png"
        ))),
        "IconEmotionUnbelievable" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_unbelievable.png"
        ))),
        "IconEmotionUnhappyVery" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_unhappy_very.png"
        ))),
        "IconEmotionUnhappy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_unhappy.png"
        ))),
        "IconEmotionUnshaven" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_unshaven.png"
        ))),
        "IconEmotionVampire" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_vampire.png"
        ))),
        "IconEmotionVictory" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_victory.png"
        ))),
        "IconEmotionViking" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_viking.png"
        ))),
        "IconEmotionWaaaht" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_waaaht.png"
        ))),
        "IconEmotionWaii" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_waii.png"
        ))),
        "IconEmotionWatermelon" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_watermelon.png"
        ))),
        "IconEmotionWhat" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_what.png"
        ))),
        "IconEmotionWhew" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_whew.png"
        ))),
        "IconEmotionWhist" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_whist.png"
        ))),
        "IconEmotionWink" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_wink.png"
        ))),
        "IconEmotionYuush" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_yuush.png"
        ))),
        "IconEmotionZedz" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_zedz.png"
        ))),
        "IconEmotionZingy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/emotion_zingy.png"
        ))),
        "IconEskimoFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/eskimo_female.png"
        ))),
        "IconEskimo" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/eskimo.png"
        ))),
        "IconFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/female.png"
        ))),
        "IconFirefighterBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/firefighter_black.png"
        ))),
        "IconFirefighter" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/firefighter.png"
        ))),
        "IconFreddy" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/freddy.png"
        ))),
        "IconGeisha" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/geisha.png"
        ))),
        "IconGladiator" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/gladiator.png"
        ))),
        "IconGomer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/gomer.png"
        ))),
        "IconGoth" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/goth.png"
        ))),
        "IconGray" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/gray.png"
        ))),
        "IconGreen" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/green.png"
        ))),
        "IconHalk" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/halk.png"
        ))),
        "IconHendrix" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/hendrix.png"
        ))),
        "IconImprisonedBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/imprisoned_black.png"
        ))),
        "IconImprisonedFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/imprisoned_female_black.png"
        ))),
        "IconImprisonedFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/imprisoned_female.png"
        ))),
        "IconImprisoned" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/imprisoned.png"
        ))),
        "IconIndianFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/indian_female.png"
        ))),
        "IconIndian" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/indian.png"
        ))),
        "IconIronman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/ironman.png"
        ))),
        "IconJason" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/jason.png"
        ))),
        "IconJawa" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/jawa.png"
        ))),
        "IconJester" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/jester.png"
        ))),
        "IconJew" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/jew.png"
        ))),
        "IconJudgeBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/judge_black.png"
        ))),
        "IconJudge" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/judge.png"
        ))),
        "IconKingBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/king_black.png"
        ))),
        "IconKing" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/king.png"
        ))),
        "IconKnight" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/knight.png"
        ))),
        "IconLeprechaun" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/leprechaun.png"
        ))),
        "IconLisa" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/lisa.png"
        ))),
        "IconMaid" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/maid.png"
        ))),
        "IconMedicalBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/medical_black.png"
        ))),
        "IconMedicalFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/medical_female_black.png"
        ))),
        "IconMedicalFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/medical_female.png"
        ))),
        "IconMedical" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/medical.png"
        ))),
        "IconMexican" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/mexican.png"
        ))),
        "IconMuslimFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/muslim_female.png"
        ))),
        "IconMuslim" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/muslim.png"
        ))),
        "IconNinja" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/ninja.png"
        ))),
        "IconNudeBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nude_black.png"
        ))),
        "IconNudeFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nude_female_black.png"
        ))),
        "IconNudeFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nude_female.png"
        ))),
        "IconNude" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nude.png"
        ))),
        "IconNunBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nun_black.png"
        ))),
        "IconNun" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/nun.png"
        ))),
        "IconOfficerBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/officer_black.png"
        ))),
        "IconOfficer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/officer.png"
        ))),
        "IconOldmanBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/oldman_black.png"
        ))),
        "IconOldman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/oldman.png"
        ))),
        "IconOldwomanBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/oldwoman_black.png"
        ))),
        "IconOldwoman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/oldwoman.png"
        ))),
        "IconOrange" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/orange.png"
        ))),
        "IconPatrick" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/patrick.png"
        ))),
        "IconPilotCivil" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/pilot_civil.png"
        ))),
        "IconPilot" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/pilot.png"
        ))),
        "IconPirate" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/pirate.png"
        ))),
        "IconPlankton" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/plankton.png"
        ))),
        "IconPoliceEngland" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/police_england.png"
        ))),
        "IconPoliceFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/police_female_black.png"
        ))),
        "IconPoliceFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/police_female.png"
        ))),
        "IconPoliceman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/policeman.png"
        ))),
        "IconPoliceman2" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/policeman(2).png"
        ))),
        "IconPriestBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/priest_black.png"
        ))),
        "IconPriest" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/priest.png"
        ))),
        "IconPumpkin" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/pumpkin.png"
        ))),
        "IconQueenBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/queen_black.png"
        ))),
        "IconQueen" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/queen.png"
        ))),
        "IconR2d2" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/r2d2.png"
        ))),
        "IconRacer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/racer.png"
        ))),
        "IconRambo" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/rambo.png"
        ))),
        "IconRed" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/red.png"
        ))),
        "IconRedskin" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/redskin.png"
        ))),
        "IconRobocop" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/robocop.png"
        ))),
        "IconSailorBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/sailor_black.png"
        ))),
        "IconSailor" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/sailor.png"
        ))),
        "IconSamurai" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/samurai.png"
        ))),
        "IconScream" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/scream.png"
        ))),
        "IconSilhouette" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/silhouette.png"
        ))),
        "IconSoldier" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/soldier.png"
        ))),
        "IconSpiderman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/spiderman.png"
        ))),
        "IconSpongeBob" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/sponge_bob.png"
        ))),
        "IconSquidward" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/squidward.png"
        ))),
        "IconStewardessBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/stewardess_black.png"
        ))),
        "IconStewardess" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/stewardess.png"
        ))),
        "IconStriperBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/striper_black.png"
        ))),
        "IconStriper" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/striper.png"
        ))),
        "IconStudentBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/student_black.png"
        ))),
        "IconStudentFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/student_female_black.png"
        ))),
        "IconStudentFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/student_female.png"
        ))),
        "IconStudent" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/student.png"
        ))),
        "IconSuit" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/suit.png"
        ))),
        "IconSuperman" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/superman.png"
        ))),
        "IconSwimmerBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/swimmer_black.png"
        ))),
        "IconSwimmerFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/swimmer_female.png"
        ))),
        "IconSwimmer" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/swimmer.png"
        ))),
        "IconTrooperCaptain" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/trooper_captain.png"
        ))),
        "IconTrooper" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/trooper.png"
        ))),
        "IconVietnameseFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/vietnamese_female.png"
        ))),
        "IconVietnamese" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/vietnamese.png"
        ))),
        "IconVikingFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/viking_female.png"
        ))),
        "IconViking" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/viking.png"
        ))),
        "IconWaiterFemaleBlack" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/waiter_female_black.png"
        ))),
        "IconWaiterFemale" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/waiter_female.png"
        ))),
        "IconWaiter" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/waiter.png"
        ))),
        "IconWicket" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/wicket.png"
        ))),
        "IconYoda" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/yoda.png"
        ))),
        "IconZorro" => Some(include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/icons/zorro.png"
        ))),
        _ => None,
    }
}
