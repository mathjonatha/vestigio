//! O que o estado faz com o histórico dos navegadores.

use super::{Estado, Situacao};
use crate::servicos::historico::Busca;

impl Estado {
    /// Guarda o pedido até o usuário confirmar o que vai ser lido.
    pub fn pedir_historico(&mut self, busca: Busca) {
        self.historico_a_confirmar = self.item_atual().map(|i| (busca, i.id()));
    }

    pub fn procurar_no_historico(&mut self) {
        let Some((busca, pedido)) = self.historico_a_confirmar.take() else { return };
        if let Some(item) = self.itens.iter().find(|i| i.id() == pedido) {
            self.procurando.insert(pedido);
            self.historico.procurar(busca, pedido, item.caminho.clone(), self.avisar.clone());
        }
    }

    /// Junta ao laudo o que a procura achou, e guarda no caso aberto.
    pub(super) fn receber_historico(&mut self) {
        while let Some((pedido, consulta)) = self.historico.proxima() {
            self.procurando.remove(&pedido);
            let Some(indice) = self.itens.iter().position(|i| i.id() == pedido) else { continue };
            let Situacao::Pronto(resultado) = &mut self.itens[indice].situacao else { continue };
            consulta.acrescentar_a(&mut resultado.laudo);
            if let Ok(json) = resultado.laudo.para_json() {
                resultado.json = json;
            }
            self.guardar_no_caso(indice);
        }
    }
}

#[cfg(test)]
mod testes {
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use nucleo::{Consulta, Falha};

    use super::*;
    use crate::estado::Item;
    use crate::servicos::historico::Historico;
    use crate::servicos::{Analise, Resultado};

    /// Só lê depois da confirmação, e nas pastas que o estado conhece: aqui, nenhuma.
    #[test]
    fn so_procura_depois_de_confirmar() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("a.txt");
        std::fs::write(&arquivo, "x").unwrap();
        let mut e = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        let laudo = nucleo::analisar(&arquivo).unwrap();
        let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
        e.itens = vec![Item::novo(arquivo, Situacao::Pronto(Box::new(resultado)))];
        e.selecionado = Some(0);
        e.pedir_historico(Busca::Navegadores);
        assert!(e.procurando.is_empty() && e.historico_a_confirmar.is_some());
        e.procurar_no_historico();
        assert_eq!(e.procurando.len(), 1);
        let prazo = Instant::now() + Duration::from_secs(20);
        while !e.procurando.is_empty() {
            e.receber();
            assert!(Instant::now() < prazo);
            std::thread::sleep(Duration::from_millis(5));
        }
        let Situacao::Pronto(r) = &e.itens[0].situacao else { panic!() };
        assert!(r.json.contains("Consulta aos navegadores"), "{}", r.json);
    }

    /// A procura neste computador passa pela mesma confirmação, e o que ela acha entra
    /// no laudo mostrado.
    #[test]
    fn os_vestigios_passam_pela_confirmacao() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("a.txt");
        std::fs::write(&arquivo, "x").unwrap();
        let mut e = Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise".into())));
        e.historico =
            Historico::em(Default::default(), Arc::new(|_| Consulta { dados: Vec::new(), falhas: vec![Falha::nova("teste", "procurou")] }));
        let laudo = nucleo::analisar(&arquivo).unwrap();
        let resultado = Resultado { json: String::new(), laudo, salvo_em: None };
        e.itens = vec![Item::novo(arquivo, Situacao::Pronto(Box::new(resultado)))];
        e.selecionado = Some(0);
        e.pedir_historico(Busca::EsteComputador);
        assert!(e.procurando.is_empty());
        e.procurar_no_historico();
        let prazo = Instant::now() + Duration::from_secs(20);
        while !e.procurando.is_empty() {
            e.receber();
            assert!(Instant::now() < prazo);
            std::thread::sleep(Duration::from_millis(5));
        }
        let Situacao::Pronto(r) = &e.itens[0].situacao else { panic!() };
        assert!(r.laudo.falhas.iter().any(|f| *f.motivo == *"procurou"));
    }
}
