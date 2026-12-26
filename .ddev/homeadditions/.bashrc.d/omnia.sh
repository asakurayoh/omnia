# Sourced by every shell of the web container, including `ddev exec`, custom commands and the app daemon.
export APP_URL=$DDEV_PRIMARY_URL
export CARGO_HOME=$OMNIA_CACHE/cargo
# One build directory per checkout: a shared one would mix up the app crates of different checkouts.
export CARGO_BUILD_BUILD_DIR=$OMNIA_CACHE/build/$DDEV_SITENAME
# Cargo's default, a job per processor thread, exhausts the memory when several checkouts compile at once.
export CARGO_BUILD_JOBS=4
