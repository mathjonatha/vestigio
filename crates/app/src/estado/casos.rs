//! O que o estado faz com os casos salvos.

use std::path::{Path, PathBuf};

use super::{Estado, Item, Situacao};
use crate::painel_casos::Confirmacao;
use crate::servicos::Resultado;

impl Estado {
    /// Abre o banco e volta ao caso que estava aberto.
    pub fn abrir_banco(&mut self, pasta: &Path) {
        self.casos.abrir_banco(pasta);
        if let Some(Some(id)) = self.casos.no_banco(|b| b.caso_aberto())
            && self.casos.lista.iter().any(|c| c.id == id)
        {
            self.abrir_caso(id);
        }
    }

    pub fn abrir_painel_casos(&mut self) {
        self.fechar_paineis();
        self.casos.atualizar_lista();
        self.casos.aberto = true;
    }

    /// Um caso novo com os laudos que já estão na lista.
    pub fn criar_caso(&mut self, nome: &str) {
        let nome = nome.trim();
        if nome.is_empty() {
            self.casos.erro = Some("Dê um nome ao caso.".into());
            return;
        }
        let Some(id) = self.casos.no_banco(|b| b.criar(nome)) else { return };
        for item in &self.itens {
            if let Situacao::Pronto(r) = &item.situacao {
                self.casos.no_banco(|b| b.guardar(id, &r.laudo));
            }
        }
        self.casos.atual = Some((id, nome.to_owned()));
        self.casos.nome.definir(nome);
        self.casos.anotacoes.definir("");
        self.casos.novo_nome.definir("");
        self.casos.no_banco(|b| b.lembrar_caso(Some(id)));
        self.casos.atualizar_lista();
    }

    /// Troca a lista pelos arquivos do caso, com os laudos guardados.
    pub fn abrir_caso(&mut self, id: i64) {
        self.casos.atualizar_lista();
        let Some(nome) = self.casos.lista.iter().find(|c| c.id == id).map(|c| c.nome.clone()) else {
            self.casos.erro = Some(casos::Erro::SemCaso.to_string());
            return;
        };
        let Some(salvos) = self.casos.no_banco(|b| b.arquivos(id)) else { return };
        let anotacoes = self.casos.no_banco(|b| b.anotacoes(id)).unwrap_or_default();
        self.esvaziar();
        for salvo in salvos {
            let situacao = match salvo.laudo {
                Ok(laudo) => {
                    let resultado = Resultado { laudo, json: salvo.json, salvo_em: Some(salvo.analisado_em) };
                    Situacao::Pronto(Box::new(resultado))
                }
                Err(motivo) => Situacao::Falhou(motivo),
            };
            self.pedidos += 1;
            let mut item = Item::novo(PathBuf::from(salvo.caminho), situacao);
            item.pedido = self.pedidos;
            self.itens.push(item);
        }
        self.casos.atual = Some((id, nome.clone()));
        self.casos.nome.definir(&nome);
        self.casos.anotacoes.definir(&anotacoes);
        self.casos.no_banco(|b| b.lembrar_caso(Some(id)));
        if !self.itens.is_empty() {
            self.selecionar(0);
        }
    }

    pub fn fechar_caso(&mut self) {
        self.esvaziar();
        self.casos.atual = None;
        self.casos.no_banco(|b| b.lembrar_caso(None));
    }

    pub fn excluir_caso(&mut self, id: i64) {
        if self.casos.no_banco(|b| b.excluir(id)).is_none() {
            return;
        }
        if self.casos.atual.as_ref().is_some_and(|(atual, _)| *atual == id) {
            self.fechar_caso();
        }
        self.casos.atualizar_lista();
    }

    pub fn renomear_caso(&mut self) {
        let Some((id, _)) = self.casos.atual else { return };
        let nome = self.casos.nome.texto().trim().to_owned();
        if nome.is_empty() {
            self.casos.erro = Some("Dê um nome ao caso.".into());
        } else if self.casos.no_banco(|b| b.renomear(id, &nome)).is_some() {
            self.casos.atual = Some((id, nome));
            self.casos.atualizar_lista();
        }
    }

    pub fn anotar(&mut self) {
        let Some((id, _)) = self.casos.atual else { return };
        let texto = self.casos.anotacoes.texto();
        self.casos.no_banco(|b| b.anotar(id, &texto));
    }

    /// Guarda no caso aberto o laudo que acabou de ficar pronto.
    pub(super) fn guardar_no_caso(&mut self, indice: usize) {
        let Some((id, _)) = self.casos.atual else { return };
        if let Some(Situacao::Pronto(r)) = self.itens.get(indice).map(|i| &i.situacao) {
            self.casos.no_banco(|b| b.guardar(id, &r.laudo));
        }
    }

    /// Tira da lista. Se o laudo está no caso aberto, pede confirmação antes.
    pub fn pedir_remocao(&mut self, indice: usize) {
        let Some(item) = self.itens.get(indice) else { return };
        match (&self.casos.atual, &item.situacao) {
            (Some(_), Situacao::Pronto(_)) => self.casos.confirmar = Some(Confirmacao::Tirar(item.id())),
            _ => self.remover(indice),
        }
    }

    /// Faz o que o usuário confirmou.
    pub fn confirmado(&mut self, o_que: Confirmacao) {
        match o_que {
            Confirmacao::Excluir(id) => self.excluir_caso(id),
            Confirmacao::Tirar(pedido) => {
                let Some(indice) = self.itens.iter().position(|i| i.id() == pedido) else { return };
                if let (Some((id, _)), Situacao::Pronto(r)) = (&self.casos.atual, &self.itens[indice].situacao) {
                    let (id, caminho) = (*id, r.laudo.caminho.clone());
                    if self.casos.no_banco(|b| b.retirar(id, &caminho)).is_none() {
                        return;
                    }
                }
                self.remover(indice);
                self.casos.atualizar_lista();
            }
        }
    }

    fn esvaziar(&mut self) {
        for item in self.itens.drain(..) {
            item.cancelamento.cancelar();
        }
        self.selecionado = None;
        self.vista.limpar();
        self.fechar_paineis();
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::servicos::Analise;

    fn estado() -> Estado {
        Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())))
    }

    /// Fechar e abrir o app mantém o caso: os laudos, o nome, as anotações e qual estava
    /// aberto.
    #[test]
    fn fechar_e_abrir_o_app_mantem_o_caso() {
        let pasta = tempfile::tempdir().unwrap();
        let arquivo = pasta.path().join("ata.txt");
        std::fs::write(&arquivo, "conteúdo").unwrap();
        let laudo = nucleo::analisar(&arquivo).unwrap();

        let mut antes = estado();
        antes.abrir_banco(pasta.path());
        let resultado = Resultado { json: String::new(), laudo: laudo.clone(), salvo_em: None };
        antes.itens = vec![Item::novo(arquivo.clone(), Situacao::Pronto(Box::new(resultado)))];
        antes.criar_caso("  Março ");
        antes.casos.anotacoes.definir("nota");
        antes.anotar();
        assert_eq!(antes.casos.erro, None);
        drop(antes);

        let mut depois = estado();
        depois.abrir_banco(pasta.path());
        assert_eq!(depois.casos.atual.as_ref().unwrap().1, "Março");
        assert_eq!(depois.casos.anotacoes.texto(), "nota");
        let Situacao::Pronto(r) = &depois.itens[0].situacao else { panic!("sem laudo") };
        assert_eq!((r.laudo == laudo, r.salvo_em.is_some()), (true, true));

        // Tirar um arquivo do caso pede confirmação; o arquivo no disco fica.
        depois.pedir_remocao(0);
        let pedido = depois.casos.confirmar.expect("tem de perguntar antes");
        assert_eq!(depois.itens.len(), 1);
        depois.confirmado(pedido);
        assert!(depois.itens.is_empty() && arquivo.exists());
        let id = depois.casos.atual.as_ref().unwrap().0;
        depois.excluir_caso(id);
        assert!(depois.casos.atual.is_none() && depois.casos.lista.is_empty());
    }
}

#[cfg(test)]
mod primeira_abertura {
    use super::*;
    use crate::painel_ajustes::PainelAjustes;
    use crate::servicos::Analise;

    fn estado() -> Estado {
        Estado::novo(Analise::com(|| {}, |_, _| Err("sem análise no teste".into())))
    }

    #[test]
    fn sem_banco_ele_e_criado_na_pasta_que_ainda_nao_existe() {
        let raiz = tempfile::tempdir().unwrap();
        let mut e = estado();
        e.abrir_banco(&raiz.path().join("nova").join("pasta"));
        assert_eq!((e.casos.erro.as_deref(), e.casos.disponivel(), e.casos.lista.len()), (None, true, 0));
    }

    /// Uma pasta de dados que não dá para gravar, um banco só para leitura e um estragado:
    /// o app abre, diz o que houve, e não altera o que já existe.
    #[test]
    fn sem_poder_gravar_ou_com_o_banco_estragado_o_app_abre_e_explica() {
        let raiz = tempfile::tempdir().unwrap();
        // A "pasta" é um arquivo: nada pode ser criado nela.
        let ocupada = raiz.path().join("ocupada");
        std::fs::write(&ocupada, "x").unwrap();
        let mut e = estado();
        e.abrir_banco(&ocupada);
        assert!(!e.casos.disponivel());
        assert!(e.casos.erro.as_deref().unwrap().contains("não pode ser gravada"), "{:?}", e.casos.erro);
        let mut ajustes = PainelAjustes::default();
        ajustes.abrir_de(mcp::Armazem::em(&ocupada));
        ajustes.escolher_tema(1);
        assert!(ajustes.erro.as_deref().unwrap().contains("não pôde ser guardada"), "{:?}", ajustes.erro);

        let pasta = raiz.path().join("leitura");
        let mut e = estado();
        e.abrir_banco(&pasta);
        e.criar_caso("antes");
        drop(e);
        let banco = pasta.join(casos::NOME_DO_BANCO);
        let mut permissoes = std::fs::metadata(&banco).unwrap().permissions();
        permissoes.set_readonly(true);
        std::fs::set_permissions(&banco, permissoes.clone()).unwrap();
        let mut e = estado();
        e.abrir_banco(&pasta);
        e.criar_caso("depois");
        let erro = e.casos.erro.clone().unwrap_or_default();
        assert!(erro.contains("não pode ser gravada"), "{erro:?}");
        drop(e);
        #[allow(clippy::permissions_set_readonly_false)]
        permissoes.set_readonly(false);
        std::fs::set_permissions(&banco, permissoes).unwrap();

        let estragada = raiz.path().join("estragado");
        std::fs::create_dir(&estragada).unwrap();
        let lixo = b"isto nao e um banco".repeat(100);
        std::fs::write(estragada.join(casos::NOME_DO_BANCO), &lixo).unwrap();
        let mut e = estado();
        e.abrir_banco(&estragada);
        assert!(!e.casos.disponivel());
        assert!(e.casos.erro.as_deref().unwrap().contains("danificado"), "{:?}", e.casos.erro);
        assert_eq!(std::fs::read(estragada.join(casos::NOME_DO_BANCO)).unwrap(), lixo);
    }
}
