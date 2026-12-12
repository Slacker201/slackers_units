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
    prefix Milli {
        aliases = [m],
        mult = 1e-3,
    }

    default_backer f64;
}

#[cfg(test)]
mod arith;
#[cfg(test)]
mod pretty_printer;
#[cfg(test)]
mod runtime_parser;
#[cfg(test)]
mod try_build;
