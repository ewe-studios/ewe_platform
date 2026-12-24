//! Use the gallery palette from Kit revision 18cbaf6b.

pub(super) const ROWS: [(&str, [&str; 11]); 9] = [
    (
        "stone",
        [
            "0c0a09", "1c1917", "292524", "44403c", "57534e", "78716c", "a8a29e", "d6d3d1",
            "e7e5e4", "f5f5f4", "fafaf9",
        ],
    ),
    (
        "red",
        [
            "450a0a", "7f1d1d", "991b1b", "b91c1c", "dc2626", "ef4444", "f87171", "fca5a5",
            "fecaca", "fee2e2", "fef2f2",
        ],
    ),
    (
        "orange",
        [
            "431407", "7c2d12", "9a3412", "c2410c", "ea580c", "f97316", "fb923c", "fdba74",
            "fed7aa", "ffedd5", "fff7ed",
        ],
    ),
    (
        "yellow",
        [
            "422006", "713f12", "854d0e", "a16207", "ca8a04", "eab308", "facc15", "fde047",
            "fef08a", "fef9c3", "fefce8",
        ],
    ),
    (
        "green",
        [
            "052e16", "14532d", "166534", "15803d", "16a34a", "22c55e", "4ade80", "86efac",
            "bbf7d0", "dcfce7", "f0fdf4",
        ],
    ),
    (
        "cyan",
        [
            "083344", "164e63", "155e75", "0e7490", "0891b2", "06b6d4", "22d3ee", "67e8f9",
            "a5f3fc", "cffafe", "ecfeff",
        ],
    ),
    (
        "blue",
        [
            "172554", "1e3a8a", "1e40af", "1d4ed8", "2563eb", "3b82f6", "60a5fa", "93c5fd",
            "bfdbfe", "dbeafe", "eff6ff",
        ],
    ),
    (
        "purple",
        [
            "3b0764", "581c87", "6b21a8", "7e22ce", "9333ea", "a855f7", "c084fc", "d8b4fe",
            "e9d5ff", "f3e8ff", "faf5ff",
        ],
    ),
    (
        "pink",
        [
            "500724", "831843", "9d174d", "be185d", "db2777", "ec4899", "f472b6", "f9a8d4",
            "fbcfe8", "fce7f3", "fdf2f8",
        ],
    ),
];
pub(super) const FEATURED: [&str; 12] = [
    "dc2626", "f87171", "2563eb", "60a5fa", "16a34a", "4ade80", "ca8a04", "facc15", "0891b2",
    "22d3ee", "9333ea", "c084fc",
];

pub(super) const DARK: [&str; 12] = [
    "f87171", "fca5a5", "60a5fa", "93c5fd", "4ade80", "86efac", "facc15", "fde047", "22d3ee",
    "67e8f9", "c084fc", "d8b4fe",
];

pub(super) fn dark_swatch(light: &str) -> Option<&'static str> {
    FEATURED
        .iter()
        .position(|color| *color == light)
        .map(|index| DARK[index])
}
