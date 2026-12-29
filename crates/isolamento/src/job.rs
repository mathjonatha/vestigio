//! Job Object do Windows. É o único módulo com `unsafe` deste crate.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::os::windows::process::CommandExt;
use std::process::{Child, Command};

use windows::Win32::Foundation::{HANDLE, INVALID_HANDLE_VALUE};
use windows::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOGPFAULTERRORBOX, SEM_NOOPENFILEERRORBOX, SetErrorMode};
use windows::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, TH32CS_SNAPTHREAD, THREADENTRY32, Thread32First, Thread32Next,
};
use windows::Win32::System::ErrorReporting::{WER_FAULT_REPORTING_FLAG_NOHEAP, WerSetFlags};
use windows::Win32::System::IO::{CreateIoCompletionPort, GetQueuedCompletionStatus, OVERLAPPED};
use windows::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_ASSOCIATE_COMPLETION_PORT, JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JOBOBJECTINFOCLASS,
    JobObjectAssociateCompletionPortInformation, JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows::Win32::System::SystemServices::JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT;
use windows::Win32::System::Threading::{CREATE_NO_WINDOW, CREATE_SUSPENDED, OpenThread, ResumeThread, THREAD_SUSPEND_RESUME};
use windows::core::PCWSTR;

/// O relatório de erros do Windows pode guardar ou enviar a memória de um processo que
/// quebra, com trechos do documento. Desliga a caixa e o relatório neste processo e, por
/// herança, nos que ele abrir.
pub(crate) fn sem_relatorio_de_erros() {
    // SAFETY: só muda o modo de erro do próprio processo.
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOGPFAULTERRORBOX | SEM_NOOPENFILEERRORBOX) };
}

/// Se o filho ainda assim quebrar de um jeito que chame o relatório (um `abort` no meio
/// de uma biblioteca), o relatório sai sem a memória dinâmica, onde está o documento.
pub(crate) fn sem_memoria_no_relatorio() {
    // SAFETY: só muda as opções de relatório do próprio processo.
    let _ = unsafe { WerSetFlags(WER_FAULT_REPORTING_FLAG_NOHEAP) };
}

/// Conjunto de processos com limite de memória. Ao ser solto, o Windows encerra todos,
/// inclusive quando quem o criou cai.
pub(crate) struct Job {
    job: OwnedHandle,
    /// Por onde o Windows avisa que um processo bateu no limite de memória.
    avisos: OwnedHandle,
}

impl Job {
    pub fn novo(memoria: usize) -> io::Result<Self> {
        // SAFETY: sem atributos de segurança nem nome; o handle novo passa a ter um só dono.
        let job = unsafe { dono(CreateJobObjectW(None, PCWSTR::null())?) };
        // SAFETY: porta nova, sem arquivo associado; o handle passa a ter um só dono.
        let avisos = unsafe { dono(CreateIoCompletionPort(INVALID_HANDLE_VALUE, None, 0, 1)?) };
        let job = Self { job, avisos };

        let mut limites = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limites.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_PROCESS_MEMORY | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
        limites.ProcessMemoryLimit = memoria;
        job.definir(JobObjectExtendedLimitInformation, &limites)?;
        let porta = JOBOBJECT_ASSOCIATE_COMPLETION_PORT { CompletionKey: std::ptr::null_mut(), CompletionPort: handle(&job.avisos) };
        job.definir(JobObjectAssociateCompletionPortInformation, &porta)?;
        Ok(job)
    }

    /// `T` precisa ser a struct que o Windows espera para a `classe`.
    fn definir<T>(&self, classe: JOBOBJECTINFOCLASS, dados: &T) -> io::Result<()> {
        // SAFETY: o job é válido e `dados` aponta para `size_of::<T>()` bytes durante a chamada.
        unsafe { SetInformationJobObject(handle(&self.job), classe, std::ptr::from_ref(dados).cast::<c_void>(), size_of::<T>() as u32)? };
        Ok(())
    }

    /// Põe o filho no job. O que ele abrir depois entra junto.
    pub fn conter(&self, filho: &Child) -> io::Result<()> {
        // SAFETY: os dois handles são válidos enquanto `self` e `filho` existirem.
        unsafe { AssignProcessToJobObject(handle(&self.job), HANDLE(filho.as_raw_handle()))? };
        Ok(())
    }

    /// Encerra todos os processos do job.
    pub fn encerrar(&self) {
        // SAFETY: o job é válido. Se falhar, soltar o job encerra do mesmo jeito.
        let _ = unsafe { TerminateJobObject(handle(&self.job), 1) };
    }

    /// Algum processo do job teve memória recusada.
    pub fn faltou_memoria(&self) -> bool {
        let (mut aviso, mut chave, mut dados) = (0u32, 0usize, std::ptr::null_mut::<OVERLAPPED>());
        // SAFETY: a porta é válida e os três destinos vivem durante a chamada. Em um job,
        // `dados` é um número de processo, não um ponteiro a seguir. Espera zero.
        while unsafe { GetQueuedCompletionStatus(handle(&self.avisos), &mut aviso, &mut chave, &mut dados, 0) }.is_ok() {
            if aviso == JOB_OBJECT_MSG_PROCESS_MEMORY_LIMIT {
                return true;
            }
        }
        false
    }
}

/// O processo nasce sem rodar e sem console; [`retomar`] o põe em execução.
pub(crate) fn criar_parado(comando: &mut Command) {
    comando.creation_flags(CREATE_SUSPENDED.0 | CREATE_NO_WINDOW.0);
}

/// Retoma um processo criado por [`criar_parado`]. A biblioteca padrão não entrega a
/// thread principal, então ela é procurada na lista de threads do sistema.
pub(crate) fn retomar(filho: &Child) -> io::Result<()> {
    // SAFETY: a foto das threads é um handle novo, com um só dono.
    let foto = unsafe { dono(CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0)?) };
    let mut thread = THREADENTRY32 { dwSize: size_of::<THREADENTRY32>() as u32, ..Default::default() };
    let mut retomadas = 0;
    // SAFETY: a foto é válida e `thread` tem o tamanho informado em `dwSize`.
    let mut ha = unsafe { Thread32First(handle(&foto), &mut thread) };
    while ha.is_ok() {
        // O número do processo não é reusado enquanto `filho` estiver aberto.
        if thread.th32OwnerProcessID == filho.id() {
            // SAFETY: pede só o direito de retomar; o handle novo tem um só dono.
            let aberta = unsafe { dono(OpenThread(THREAD_SUSPEND_RESUME, false, thread.th32ThreadID)?) };
            // SAFETY: o handle é válido e tem o direito pedido acima.
            if unsafe { ResumeThread(handle(&aberta)) } == u32::MAX {
                return Err(io::Error::last_os_error());
            }
            retomadas += 1;
        }
        // SAFETY: como em Thread32First.
        ha = unsafe { Thread32Next(handle(&foto), &mut thread) };
    }
    if retomadas == 0 { Err(io::Error::other("o processo criado não foi encontrado")) } else { Ok(()) }
}

/// # Safety
/// `novo` precisa ser um handle válido que ninguém mais vai fechar.
unsafe fn dono(novo: HANDLE) -> OwnedHandle {
    // SAFETY: garantido por quem chama.
    unsafe { OwnedHandle::from_raw_handle(novo.0) }
}

fn handle(dono: &OwnedHandle) -> HANDLE {
    HANDLE(dono.as_raw_handle())
}
