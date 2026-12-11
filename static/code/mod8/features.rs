// No Playground não há Cargo.toml, então nenhuma feature está declarada.
// O `allow` mantém o exemplo autocontido quando não há --check-cfg.
#![allow(unexpected_cfgs)]

fn main() {
    // `cfg!` é uma expressão: o compilador devolve `true` ou `false`.
    if cfg!(feature = "relatorios") {
        println!("Relatórios habilitados");
    } else {
        println!("Build enxuto: sem o módulo de relatórios");
    }

    // `#[cfg]` remove o bloco por inteiro quando a feature não existe.
    #[cfg(feature = "extra")]
    {
        println!("Recurso extra compilado");
    }

    println!("Este código está sempre presente");
}
