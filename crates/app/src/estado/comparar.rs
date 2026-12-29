//! O que o estado faz com a comparação de dois arquivos.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use nucleo::{Laudo, TipoSecao};
use relatorio::{DocumentoDeComparacao, Lado, frase, leitura, ressalva, separar_partes};

use super::{Estado, Situacao};
use crate::servicos::comparar::{Comparador, Extrair};

/// Ordem na tabela e nome do campo.
type Chave = ((u8, u8), String);

/// Valores de um campo nos dois lados.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinhaDeMetadado {
    pub campo: String,
    pub a: String,
    pub b: String,
}

impl LinhaDeMetadado {
    pub fn difere(&self) -> bool {
        self.a != self.b
    }
}

/// O lugar de um campo na tabela: primeiro o que o documento diz de si (autor, programa,
/// datas), depois o resto dele, e por último o que é só desta cópia e os hashes.
fn ordem(secao: TipoSecao, campo: &str) -> (u8, u8) {
    let grupo = match secao {
        TipoSecao::Metadados => 0,
        TipoSecao::Identificacao => 1,
        TipoSecao::Origem => 2,
        TipoSecao::Sistema => 3,
        TipoSecao::Integridade => 4,
    };
    let dentro = match secao {
        TipoSecao::Metadados if campo.starts_with("Autor") || campo.contains("Modificado por") => 0,
        TipoSecao::Metadados if campo.starts_with("Programa") || campo.starts_with("Produtor") => 1,
        TipoSecao::Metadados if campo.contains("Data") || campo.contains("data") => 2,
        _ => 3,
    };
    (grupo, dentro)
}

/// Os campos de um laudo, já na ordem da tabela.
fn metadados(laudo: &Laudo) -> BTreeMap<Chave, String> {
    let mut campos = BTreeMap::new();
    for secao in &laudo.secoes {
        for dado in leitura::juntar(&secao.dados).iter() {
            let nome = match &secao.grupo {
                Some(grupo) => format!("{grupo}: {}", dado.campo),
                None => dado.campo.to_string(),
            };
            let valor: &mut String = campos.entry((ordem(secao.tipo, &dado.campo), nome)).or_default();
            if !valor.is_empty() {
                valor.push_str("; ");
            }
            valor.push_str(&dado.valor.to_string());
        }
    }
    campos
}

impl Estado {
    /// Liga a comparação ao processo isolado.
    pub fn ligar_comparacao(&mut self, extrair: Extrair) {
        self.comparar.comparador = Some(Comparador::novo(extrair, Arc::clone(&self.avisar)));
    }

    /// Abre "Comparar" com o arquivo da tela de um lado e a escolha do outro.
    pub fn abrir_comparacao(&mut self) {
        let atual = self.item_atual().map(|i| i.caminho.clone());
        self.fechar_paineis();
        self.comparar.aberto = true;
        if atual.is_some() && self.comparar.lados[0] != atual {
            self.parar_comparacao();
            self.comparar.lados = [atual, None];
            self.comparar.resultado = None;
        }
        self.comparar.escolhendo = self.comparar.lados.iter().position(Option::is_none);
        self.comparar.busca.definir("");
        self.comparar.exportado = None;
    }

    /// Põe um arquivo num lado; com os dois, compara.
    pub fn escolher_lado(&mut self, lado: usize, caminho: PathBuf) {
        let outro = 1 - lado.min(1);
        if self.comparar.lados[outro].as_ref() == Some(&caminho) {
            // O mesmo arquivo dos dois lados não diz nada: os lados trocam.
            self.comparar.lados[outro] = self.comparar.lados[lado].take();
        }
        self.comparar.lados[lado] = Some(caminho);
        self.comparar.escolhendo = self.comparar.lados.iter().position(Option::is_none);
        self.comparar_os_dois();
    }

    pub fn comparar_os_dois(&mut self) {
        self.parar_comparacao();
        self.comparar.resultado = None;
        self.comparar.exportado = None;
        let [Some(a), Some(b)] = &self.comparar.lados else { return };
        let (a, b) = (a.clone(), b.clone());
        if let Some(comparador) = &mut self.comparar.comparador {
            comparador.comparar(a, b);
            self.comparar.andando = true;
        }
    }

    pub fn parar_comparacao(&mut self) {
        if let Some(comparador) = &mut self.comparar.comparador {
            comparador.cancelar();
        }
        self.comparar.andando = false;
    }

    /// Arquivos soltos na tela de comparação: entram na lista e o primeiro vai para o lado
    /// que falta, ou para B.
    pub fn soltar_na_comparacao(&mut self, caminhos: Vec<String>) {
        let arquivos: Vec<PathBuf> = caminhos.into_iter().map(PathBuf::from).filter(|c| !c.is_dir()).collect();
        let Some(primeiro) = arquivos.first().cloned() else { return };
        self.incluir(arquivos);
        let lado = self.comparar.lados.iter().position(Option::is_none).unwrap_or(1);
        self.escolher_lado(lado, primeiro);
    }

    pub(super) fn receber_comparacao(&mut self) {
        let Some(comparador) = &self.comparar.comparador else { return };
        if let Some(resultado) = comparador.proxima() {
            self.comparar.andando = false;
            self.comparar.resultado = Some(resultado);
        }
        if let Some(gravada) = comparador.gravada() {
            self.comparar.exportando = false;
            self.comparar.exportado = Some(gravada);
        }
    }

    fn laudo_de(&self, lado: usize) -> Option<&Laudo> {
        let caminho = self.comparar.lados[lado].as_ref()?;
        self.itens.iter().find(|i| i.caminho == *caminho).and_then(|i| match &i.situacao {
            Situacao::Pronto(r) => Some(&r.laudo),
            _ => None,
        })
    }

    /// Os lados cujo conteúdo, lido agora, já não é o do laudo que dá os metadados.
    pub fn mudaram_desde_o_laudo(&self) -> Vec<&'static str> {
        let Some(Ok(feita)) = &self.comparar.resultado else { return Vec::new() };
        [(0, "A"), (1, "B")]
            .into_iter()
            .filter(|&(lado, _)| {
                let hash = self.laudo_de(lado).and_then(|l| {
                    let dados = l.secoes.iter().filter(|s| s.tipo == TipoSecao::Integridade).flat_map(|s| &s.dados);
                    dados.into_iter().find(|d| d.campo == "SHA-256").map(|d| d.valor.to_string())
                });
                hash.is_some_and(|h| h != feita.identidades[lado].0)
            })
            .map(|(_, nome)| nome)
            .collect()
    }

    /// Os campos dos dois laudos, lado a lado; `None` enquanto algum não está pronto.
    pub fn linhas_de_metadados(&self) -> Option<Vec<LinhaDeMetadado>> {
        let (a, b) = (metadados(self.laudo_de(0)?), metadados(self.laudo_de(1)?));
        let mut campos: Vec<&Chave> = a.keys().chain(b.keys()).collect();
        campos.sort();
        campos.dedup();
        let valor = |m: &BTreeMap<Chave, String>, c: &Chave| m.get(c).cloned().unwrap_or_else(|| "não há".into());
        Some(campos.into_iter().map(|c| LinhaDeMetadado { campo: c.1.clone(), a: valor(&a, c), b: valor(&b, c) }).collect())
    }

    /// A comparação da tela como vai para o PDF.
    pub(crate) fn documento_da_comparacao(&self) -> Option<DocumentoDeComparacao> {
        let (Some(Ok(feita)), [Some(a), Some(b)]) = (&self.comparar.resultado, &self.comparar.lados) else { return None };
        let lado = |caminho: &PathBuf, (sha256, tamanho): &(String, u64)| Lado {
            nome: caminho.file_name().unwrap_or_default().to_string_lossy().into_owned(),
            caminho: caminho.display().to_string(),
            sha256: sha256.clone(),
            tamanho: *tamanho,
        };
        let c = &feita.comparacao;
        let (diferencas, partes_diferentes) = separar_partes(&c.diferencas);
        let (iguais, partes_iguais) = separar_partes(&c.iguais);
        let partes = partes_diferentes.into_iter().chain(partes_iguais.into_iter().map(|p| format!("{p}: igual")));
        Some(DocumentoDeComparacao {
            a: lado(a, &feita.identidades[0]),
            b: lado(b, &feita.identidades[1]),
            frase: frase(c.camada, c.relacao, !c.incompleto.is_empty()).into(),
            ressalva: ressalva(c.camada, c.relacao).map(str::to_owned),
            motivos: c.motivos.clone(),
            diferencas,
            iguais,
            incompleto: c.incompleto.clone(),
            partes: partes.collect(),
            metadados: self
                .linhas_de_metadados()
                .unwrap_or_default()
                .into_iter()
                .filter(LinhaDeMetadado::difere)
                .map(|l| [l.campo, l.a, l.b])
                .collect(),
        })
    }

    pub fn exportar_comparacao(&mut self, pasta: String) {
        let Some(documento) = self.documento_da_comparacao() else { return };
        if let Some(comparador) = &self.comparar.comparador {
            comparador.exportar(documento, pasta.into());
            self.comparar.exportando = true;
            self.comparar.exportado = None;
        }
    }
}

#[cfg(test)]
mod testes;

#[cfg(test)]
mod testes_da_ordem {
    use super::*;

    #[test]
    fn autor_programa_e_datas_vem_antes() {
        let m = TipoSecao::Metadados;
        let mut campos = [
            (TipoSecao::Integridade, "SHA-256"),
            (TipoSecao::Sistema, "Acessado em"),
            (m, "Data de criação"),
            (m, "Palavras-chave"),
            (m, "Programa"),
            (m, "Autor"),
            (TipoSecao::Identificacao, "Tipo real"),
        ];
        campos.sort_by_key(|(s, c)| ordem(*s, c));
        let nomes: Vec<&str> = campos.iter().map(|(_, c)| *c).collect();
        assert_eq!(nomes, ["Autor", "Programa", "Data de criação", "Palavras-chave", "Tipo real", "Acessado em", "SHA-256"]);
    }
}
