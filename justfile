default: run-dbg

run-dbg:
    RUST_LOG="info,granita=debug" GRANITA_CONFIG="." cargo run --bin granita
