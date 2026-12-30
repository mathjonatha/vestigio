//! A janela do app e o laço de quadros.

use core::cell::Cell;
use core::ffi::c_void;
use std::any::Any;
use std::ffi::CString;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::{Arc, Mutex, PoisonError};

use cui_sys as sys;

use crate::Ui;

/// O tema que o usuário escolheu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tema {
    /// O do Windows.
    #[default]
    Sistema,
    Claro,
    Escuro,
}

thread_local! {
    /// Pedido pela tela e aplicado pelo laço, que é quem conhece a janela.
    static PEDIDO_DE_TEMA: Cell<Option<Tema>> = const { Cell::new(None) };
    static PEDIDO_DE_FIM: Cell<bool> = const { Cell::new(false) };
}

/// Fecha a janela desta thread no próximo quadro, como se o usuário a fechasse.
pub fn pedir_fim() {
    PEDIDO_DE_FIM.set(true);
}

/// Troca o tema da janela desta thread, no próximo quadro.
pub fn pedir_tema(tema: Tema) {
    PEDIDO_DE_TEMA.set(Some(tema));
}

/// # Safety
/// `app` é o app em execução, nesta thread.
unsafe fn aplicar_tema(app: *mut sys::cui_app) {
    let Some(tema) = PEDIDO_DE_TEMA.take() else { return };
    // SAFETY: a condição da função.
    unsafe {
        sys::cui_app_follow_system_theme(app, tema == Tema::Sistema);
        match tema {
            Tema::Sistema => {}
            Tema::Claro => sys::cui_set_theme(sys::cui_app_ui(app), sys::CUI_THEME_LIGHT),
            Tema::Escuro => sys::cui_set_theme(sys::cui_app_ui(app), sys::CUI_THEME_DARK),
        }
        sys::cui_app_wake(app);
    }
}

/// Acorda a janela a partir de outra thread, quando um resultado fica pronto.
#[derive(Clone)]
pub struct Despertador(Arc<Mutex<App>>);

struct App(*mut sys::cui_app);
// SAFETY: outras threads só usam o ponteiro em cui_app_wake, que o CUI permite, e sob o Mutex.
unsafe impl Send for App {}

impl Despertador {
    pub fn acordar(&self) {
        let app = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: o ponteiro é válido ou nulo (depois de fechar), e nulo é ignorado.
        unsafe { sys::cui_app_wake(app.0) }
    }

    fn desligar(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).0 = core::ptr::null_mut();
    }
}

#[must_use = "chame .abrir(...)"]
pub struct Janela<'a> {
    titulo: &'a str,
    largura: i32,
    altura: i32,
    fixa: bool,
}

struct Laco<'a> {
    quadro: &'a mut dyn FnMut(&mut Ui),
    ocupado: Cell<bool>,
    panico: Option<Box<dyn Any + Send>>,
}

unsafe extern "C" fn desenhar(ctx: *mut sys::cui_ctx, dados: *mut c_void) {
    let laco = dados.cast::<Laco>();
    // SAFETY: `dados` aponta para o Laco de `abrir`, vivo durante todo o laço. `ocupado`
    // impede a reentrada (um diálogo do sistema pode pedir um quadro ao vivo).
    unsafe {
        if (*laco).ocupado.replace(true) {
            return;
        }
        // Um panic não pode atravessar o C: é guardado aqui e retomado em `abrir`.
        if let Err(p) = catch_unwind(AssertUnwindSafe(|| ((*laco).quadro)(&mut Ui::novo(ctx)))) {
            (*laco).panico = Some(p);
            sys::cui_app_quit(core::ptr::null_mut());
        }
        (*laco).ocupado.set(false);
    }
}

impl<'a> Janela<'a> {
    pub fn nova(titulo: &'a str) -> Self {
        Self { titulo, largura: 1280, altura: 820, fixa: false }
    }

    /// Uma janela pequena que não muda de tamanho, para uma tarefa só: o instalador.
    pub fn de_tamanho_fixo(titulo: &'a str, largura: u16, altura: u16) -> Self {
        Self { titulo, largura: largura.into(), altura: altura.into(), fixa: true }
    }

    /// Abre a janela e chama `quadro` até ela fechar. `iniciar` recebe o [`Despertador`]
    /// e devolve o estado do app. Retorna `false` se a janela não pôde ser criada.
    pub fn abrir<E>(self, iniciar: impl FnOnce(Despertador) -> E, mut quadro: impl FnMut(&mut Ui, &mut E)) -> bool {
        let titulo = CString::new(self.titulo.replace('\0', " ")).unwrap_or_default();
        let descricao = sys::cui_app_desc {
            title: titulo.as_ptr(),
            width: self.largura,
            height: self.altura,
            min_width: self.largura.min(480),
            min_height: self.altura.min(420),
            fixed_size: self.fixa,
            follow_system_theme: true,
            // A janela é toda do app: ver BarraTitulo.
            custom_title_bar: true,
            accent: sys::CUI_ACCENT_BLUE,
            ..Default::default()
        };
        // SAFETY: a descrição vive durante a chamada.
        let app = unsafe { sys::cui_app_create(&descricao) };
        if app.is_null() {
            return false;
        }
        let despertador = Despertador(Arc::new(Mutex::new(App(app))));
        let mut estado = iniciar(despertador.clone());
        let mut fechado = |ui: &mut Ui| quadro(ui, &mut estado);
        let mut laco = Laco { quadro: &mut fechado, ocupado: Cell::new(false), panico: None };
        let dados = (&raw mut laco).cast::<c_void>();
        // SAFETY: app é válido até cui_app_destroy, e `laco` vive mais que o laço. O despertador
        // é desligado antes da destruição.
        let panico = unsafe {
            sys::cui_app_set_live_frame(app, Some(desenhar), dados);
            aplicar_tema(app);
            while sys::cui_app_frame(app) {
                desenhar(sys::cui_app_ui(app), dados);
                aplicar_tema(app);
                if PEDIDO_DE_FIM.take() {
                    sys::cui_app_quit(app);
                }
            }
            despertador.desligar();
            sys::cui_app_destroy(app);
            (*dados.cast::<Laco>()).panico.take()
        };
        if let Some(p) = panico {
            resume_unwind(p);
        }
        true
    }
}
