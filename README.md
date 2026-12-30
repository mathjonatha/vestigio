<p align="center"><img src="imagens/icone.png" width="112" alt="Vestígio icon"></p>

<h1 align="center">Vestígio</h1>

<p align="center"><b>English</b> · <a href="README.pt.md">Português</a> · <a href="README.es.md">Español</a></p>

<p align="center">Every file holds more than it shows.<br>Vestígio opens a document, a photo or an email and tells you <b>what was hidden, what was changed and where it came from</b>.</p>

<p align="center">
<a href="../../releases/latest/download/Vestigio-instalador.exe"><b>Download for Windows</b></a>
&nbsp;&nbsp;·&nbsp;&nbsp;
<a href="#try-it-with-the-sample-files"><b>Sample files</b></a>
&nbsp;&nbsp;·&nbsp;&nbsp;
<a href="../../releases/latest">What's new</a>
</p>

<p align="center"><img src="imagens/laudo.png" width="860" alt="Report on a PDF: the alert shows the text that was under the black bar, the white text and the text outside the page"></p>

You receive a contract, a quote, a photo, a copy of a document. It looks normal. But did the amount change after you agreed on it? Does the black bar really cover what is underneath? Was the photo cropped? Who made this file, and when?

Vestígio ("trace" in Portuguese) answers by looking inside the file, not just at the page. And it does so **on your computer**: the file is not sent anywhere and is never modified.

## What was under the black bar

Many editors keep, inside the photo, a thumbnail from before the edit. Vestígio shows both side by side.

<p align="center"><img src="imagens/foto.png" width="860" alt="A photo with the car's license plate covered by a bar, next to the thumbnail in which the plate can be read"></p>

## Where the photo was taken, and with what

A photo can store the camera, the lens, the time and even the exact place. Vestígio shows it all, with a map that works offline, and warns you when the time does not match the place.

<p align="center"><img src="imagens/local.png" width="860" alt="Report on a photo with the camera, aperture, ISO, date and a map with the point where it was taken, in São Paulo"></p>

## What changed between two files

Pick two files and see what is the same, what is different, and whether one is an older version of the other.

<p align="center"><img src="imagens/comparar.png" width="860" alt="Two reports compared: the amount went from 4,200 to 7,900 and the last editor changed"></p>

## What was deleted but is still there

Corrected text, review comments, an earlier version of the document: deleting it from the screen does not always delete it from the file. It works even for an attachment inside an email.

<p align="center"><img src="imagens/email.png" width="860" alt="Email with a Word document attached: the report shows the deleted sentence and the hidden text of the attachment"></p>

## Who it is for

- **People who receive important documents** and want to check them before signing, paying or publishing.
- **People about to send a file** who want to know what it gives away: names, comments, text that seemed deleted.
- **Journalists, lawyers, examiners, teachers and companies** who need to understand the history of a file and keep it in a report.
- **People investigating a leak** who need to know where a copy came from.

## What it finds

| File type | What Vestígio shows |
|---|---|
| PDF | Text under a bar, in the background color or outside the page; earlier versions; a digital signature that does not match; attachments |
| Word, Excel and PowerPoint | Deleted text, comments, who edited it and when, hidden sheets and slides, links to other files |
| Photos | A thumbnail that differs from the image, camera, date, location when present, another file appended at the end, QR codes and text in the image |
| Emails | The path the message took, and each attachment examined from the inside |
| ZIP | Every file inside, examined as if it were outside |
| Video and audio | Device, program and dates stored in the file |
| Any file | Its true type, even with the wrong extension, and the code that proves it has not changed |

It can also look, only when you ask, for the file in your browser's download history, in the Recycle Bin or among the items opened on this computer.

## A report anyone can understand

Each piece of information says where it came from and whether it is a **fact** or a **sign**. Vestígio gives no verdict: it shows what it found, what that does not prove and what could not be known. The report comes as a PDF and as a spreadsheet.

<p align="center"><img src="imagens/pdf.png" width="640" alt="First page of the PDF report, with the summary of the files and an explanation of how to read it"></p>

## How to use

1. [Download the installer](../../releases/latest/download/Vestigio-instalador.exe). Everything is included: there is nothing else to install.
2. Open it and click **Instalar** (Install). Windows may show a warning, because the app does not come from the store: click **More info** and then **Run anyway**.
3. Open Vestígio and drag one file, several files or a whole folder into the window.

The app updates itself when a new version comes out. You can turn this off in **Configurações** (Settings).

## Try it with the sample files

All of them were made for this project; names and amounts are fictional, and the text is in Portuguese. Click to download, then drag them into Vestígio.

| File | What to find out |
|---|---|
| [proposta-com-tarja.pdf](../../raw/main/exemplos/proposta-com-tarja.pdf) | What is under the black bar, plus two texts that do not appear on the page |
| [contrato-alterado.pdf](../../raw/main/exemplos/contrato-alterado.pdf) | What the rent and the late fee were before the change, and who changed them |
| [ata-com-texto-apagado.docx](../../raw/main/exemplos/ata-com-texto-apagado.docx) | What the minutes said before they were corrected |
| [email-com-anexo.eml](../../raw/main/exemplos/email-com-anexo.eml) | What the attachment gives away without anyone opening it |
| [foto-com-tarja.jpg](../../raw/main/exemplos/foto-com-tarja.jpg) | The license plate |
| [foto-com-local.jpg](../../raw/main/exemplos/foto-com-local.jpg) | Where, when and with which settings it was taken |
| [relatorio-original.docx](../../raw/main/exemplos/relatorio-original.docx) and [relatorio-modificado.docx](../../raw/main/exemplos/relatorio-modificado.docx) | Use **Comparar** (Compare) and find the amount that changed |

## Good to know

- **Your files do not leave your computer.** The app only uses the internet to ask GitHub whether there is a new version. If you ask to see where a photo was taken on an online map, your browser opens it, and only the coordinates are sent. There is no sign-up, no ads and no usage tracking.
- **It can be wrong.** An alert is an invitation to look closer, not an accusation. Ordinary programs sometimes hide text unintentionally.
- **Finding nothing does not prove that a file is authentic.** Someone who rebuilds a file from scratch can erase the signs.
- Rather not install? The [single-file version](../../releases/latest/download/vestigio.exe) does the same. To remove the installed one, use **Installed apps** in Windows; you choose whether your saved cases go too.
- If you use an AI program such as Claude Code, you can let it request reports on the folders you choose. It starts off, and the text of your documents is not handed over.
- It runs on 64-bit Windows 10 and 11. The app is in Portuguese for now; English and Spanish will come later.

## Credits

- Photo, video and audio data read with [ExifTool](https://exiftool.org), by Phil Harvey, in the Windows package by [Oliver Betz](https://oliverbetz.de).
- Cities on the map: [GeoNames](https://www.geonames.org), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), condensed by ExifTool and by us.
- Interface built with [CUI](https://github.com/mathjonatha/CUI), using the Inter and Geist fonts (SIL Open Font License) and Lucide icons (ISC).
- Code under the [GPL-3.0](LICENSE) license. Third-party parts follow their own licenses, in [LICENCAS-DE-TERCEIROS.txt](LICENCAS-DE-TERCEIROS.txt).
