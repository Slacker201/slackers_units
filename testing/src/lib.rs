#[cfg(test)]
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

#[cfg(test)]
mod arith;
#[cfg(test)]
mod pretty_printer;
#[cfg(test)]
mod runtime_parser;
#[cfg(test)]
mod try_build;
