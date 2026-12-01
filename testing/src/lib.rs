slackers_units::system! {
    base Meter;
    base Second;
    unit Meter {
        aliases = [m, meter],
    }
    unit Second {
        aliases = [s, second],
    }
}
mod arith;
mod runtime_parser;
mod try_build;
