use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Country {
    pub code: &'static str,
    pub name: &'static str,
}

/// The countries a store can sell to, by name.
pub const SUPPORTED: [Country; 15] = [
    Country {
        code: "AU",
        name: "Australia",
    },
    Country {
        code: "BR",
        name: "Brazil",
    },
    Country {
        code: "CA",
        name: "Canada",
    },
    Country {
        code: "FR",
        name: "France",
    },
    Country {
        code: "DE",
        name: "Germany",
    },
    Country {
        code: "IN",
        name: "India",
    },
    Country {
        code: "ID",
        name: "Indonesia",
    },
    Country {
        code: "IT",
        name: "Italy",
    },
    Country {
        code: "JP",
        name: "Japan",
    },
    Country {
        code: "MY",
        name: "Malaysia",
    },
    Country {
        code: "NL",
        name: "Netherlands",
    },
    Country {
        code: "SG",
        name: "Singapore",
    },
    Country {
        code: "ES",
        name: "Spain",
    },
    Country {
        code: "GB",
        name: "United Kingdom",
    },
    Country {
        code: "US",
        name: "United States",
    },
];
