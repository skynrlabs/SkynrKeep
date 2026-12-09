//! Optional starter list of common accounts, offered on first run.
//! Rows: (category, service, what it's for).

pub const STARTER: &[(&str, &str, &str)] = &[
    (
        "Email",
        "Main email",
        "Most other accounts reset their passwords through it.",
    ),
    (
        "Phone",
        "Mobile phone",
        "Phone passcode and carrier account",
    ),
    (
        "Phone",
        "Apple ID / Google account",
        "Phone backups, photos, app purchases",
    ),
    ("Money", "Bank", "Everyday banking"),
    ("Money", "Credit card", ""),
    ("Money", "PayPal", ""),
    ("Bills", "Internet provider", ""),
    ("Bills", "Electricity / utilities", ""),
    (
        "Subscriptions",
        "Streaming services",
        "Netflix, Spotify and similar",
    ),
    (
        "Subscriptions",
        "Cloud storage / photos",
        "Where family photos and files are kept",
    ),
    (
        "Social media",
        "Facebook / Instagram",
        "Can be memorialized or closed",
    ),
    (
        "Developer",
        "GitHub",
        "Source code. A named successor can request access.",
    ),
    (
        "Developer",
        "Domain registrar",
        "Domains renew yearly, or they lapse",
    ),
    ("Developer", "Web hosting", ""),
    (
        "Developer",
        "App stores",
        "Google Play, Microsoft Store, Apple, itch.io",
    ),
];
