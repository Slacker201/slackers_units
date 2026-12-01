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
mod try_build;
mod runtime_parser;
