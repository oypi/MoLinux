#!/usr/bin/env python3
"""Render offline Molinux 7.0 «Cervantes» HTML documentation:
1) Student Practical Guide (guia-estudiante.html)
2) Teacher Handbook + PDI + DNIe/FNMT/AutoFirma Guide (manual-profesorado.html)
3) School Principal & ICT Coordinator Handbook (manual-direccion-tic.html)
4) Historical Molinux Credits & About page (about-molinux.html)
5) Classic Molinux Recipes manual (recipes.html)
"""

import html
import re
import sys
from pathlib import Path

BASE_CSS = """
  <style>
    body { font-family: Ubuntu, system-ui, sans-serif; max-width: 960px; margin: 28px auto; padding: 0 20px; background: #f6f3f0; color: #1c1917; line-height: 1.62; }
    header { background: linear-gradient(135deg, #4a0b19, #8f1a33); color: #fff; padding: 22px 26px; border-radius: 12px; margin-bottom: 20px; }
    header h1 { margin: 0 0 6px 0; font-size: 24px; color: #fff; }
    header p { margin: 0; color: #fce8e0; }
    .notice { background: #fff7ed; border: 1px solid #fed7aa; border-left: 5px solid #c2410c; border-radius: 8px; padding: 12px 16px; margin-bottom: 16px; font-size: 0.92em; color: #431407; }
    .card { background: #fff; border: 1px solid #e3dbd5; border-radius: 10px; padding: 18px 22px; margin-bottom: 16px; }
    h2 { color: #8f1a33; margin-top: 0; font-size: 18px; }
    code, pre { background: #f3ece8; padding: 2px 6px; border-radius: 4px; font-size: 0.91em; color: #5f0e20; }
    pre { padding: 12px 14px; overflow-x: auto; border: 1px solid #e7ddd7; }
    ul, ol { padding-left: 22px; margin: 8px 0; }
    a { color: #8f1a33; font-weight: 600; }
    .nav { margin-top: 22px; padding-top: 12px; border-top: 1px solid #dcd3cd; font-size: 0.92em; }
  </style>
"""

FOOTER_NAV = """
  <div class="nav">
    <a href="../index.html">← Inicio Molinux 7.0</a> ·
    <a href="./guia-estudiante.html">Guía del Alumnado</a> ·
    <a href="./manual-profesorado.html">Manual del Profesorado</a> ·
    <a href="./manual-direccion-tic.html">Manual Dirección y TIC</a> ·
    <a href="./about-molinux.html">Créditos Históricos</a>
  </div>
"""

DISCLAIMER_HTML = """
  <div class="notice">
    <strong>Proyecto Comunitario Independiente (Licencia GPL-3.0):</strong> Molinux 7.0 «Cervantes» está mantenido de forma independiente por <strong>oneypi (oypi)</strong> como renovación educativa abierta basada en Ubuntu 26.04 LTS en homenaje al histórico proyecto Molinux (2005–2011). No está afiliado ni respaldado oficialmente por la Junta de Comunidades de Castilla-La Mancha (JCCM).
  </div>
"""

STUDENT_GUIDE_HTML = f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Guía del Alumnado — Molinux 7.0 «Cervantes»</title>
  {BASE_CSS}
</head>
<body>
  <header>
    <h1>Guía Práctica del Alumnado — Molinux 7.0 «Cervantes»</h1>
    <p>Manual offline para colegios e institutos · EducamosCLM, Infantil/Primaria, Robótica, Diseño y Seguridad Digital</p>
  </header>
  {DISCLAIMER_HTML}
  <section class="card">
    <h2>1. Acceso a EducamosCLM y Correo/Aulas Virtuales</h2>
    <ul>
      <li><strong>Portal único web:</strong> <a href="https://educacion.castillalamancha.es/educamosclm">https://educacion.castillalamancha.es/educamosclm</a>.</li>
      <li>Desde la portada oficial puedes entrar con tus credenciales educativas de alumno/familia o acceder a las Aulas Virtuales.</li>
    </ul>
  </section>
  <section class="card">
    <h2>2. Infantil, Primaria y Ciencias</h2>
    <ul>
      <li><strong>GCompris, TuxPaint y TuxMath:</strong> decenas de actividades guiadas de lectura, lógica, dibujo libre y cálculo mental sin conexión.</li>
      <li><strong>Step, Kalzium, Avogadro, KGeography y Stellarium:</strong> simulador interactivo de física (mecánica, gravedad y choques), tabla periódica, química 3D, mapas interactivos y planetario en tiempo real.</li>
      <li><strong>GeoGebra, Dr. Geo, wxMaxima, GNU Octave, i2e y Gonvert:</strong> geometría dinámica, álgebra simbólica, cálculo numérico, diccionario inglés↔español y conversor de 981 unidades.</li>
    </ul>
  </section>
  <section class="card">
    <h2>3. Electricidad, Electrónica, Robótica y Diseño 3D (Alternativas Open Source)</h2>
    <ul>
      <li><strong>SimulIDE y Logisim / TkGate:</strong> simuladores visuales en tiempo real de circuitos eléctricos y electrónicos (lámparas, interruptores, LEDs, osciloscopio, Arduino y puertas lógicas — alternativa libre ideal a los simuladores clásicos de taller eléctrico).</li>
      <li><strong>KiCad, Fritzing, Arduino IDE y QElectroTech:</strong> diseño completo de esquemas eléctricos, protoboard, programación de microcontroladores y placas PCB profesionales.</li>
      <li><strong>Thonny (Python/MicroPython) y Geany:</strong> depuración visual paso a paso y programación para placas <em>Raspberry Pi Pico</em>, <em>ESP32</em> o <em>micro:bit</em>.</li>
      <li><strong>Blender, LibreCAD, OpenSCAD y Sweet Home 3D:</strong> modelado y animación 3D, diseño CAD técnico, impresión 3D paramétrica y arquitectura.</li>
      <li><strong>GIMP, Krita, Inkscape, Kdenlive, Audacity, MuseScore 3, LMMS, Scribus y LibreOffice:</strong> edición fotográfica e ilustración, montaje de vídeo, música, maquetación editorial y suite ofimática completa.</li>
    </ul>
  </section>
  <section class="card">
    <h2>4. Ciberseguridad Básica en el Aula</h2>
    <ul>
      <li>Los pendrives USB en Molinux se montan de forma segura sin permitir la ejecución directa de programas sospechosos (<code>noexec</code>).</li>
      <li>No ejecutes scripts desconocidos ni conectes memorias ajenas sin permiso docente; ante cualquier duda, pide al coordinador TIC que analice la unidad con ClamAV desde <em>Molinux Fleet</em>.</li>
    </ul>
  </section>
  {FOOTER_NAV}
</body>
</html>
"""

TEACHER_MANUAL_HTML = f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Manual del Profesorado — Molinux 7.0 «Cervantes»</title>
  {BASE_CSS}
</head>
<body>
  <header>
    <h1>Manual del Profesorado — Molinux 7.0 «Cervantes»</h1>
    <p>Pizarra Digital (PDI), grabación de clases, control de aula, firma digital, DNIe y certificados FNMT/Cl@ve</p>
  </header>
  {DISCLAIMER_HTML}
  <section class="card">
    <h2>1. Pizarra Digital Interactiva (OpenBoard) y Grabación de Clases</h2>
    <ul>
      <li><strong>OpenBoard:</strong> pizarra digital libre incluida de fábrica. Permite importar exámenes o apuntes en PDF, anotar con lápiz táctil o ratón sobre cualquier documento, usar regla/compás virtual y exportar la clase completa en PDF.</li>
      <li><strong>VokoscreenNG:</strong> grabador de escritorio ligero con captura de micrófono, webcam opcional y área seleccionada para subir vídeo-explicaciones a las Aulas Virtuales de EducamosCLM.</li>
      <li><strong>PDF Arranger:</strong> utilice este gestor gráfico para unir, rotar, reordenar o extraer páginas concretas de boletines, rúbricas o exámenes PDF en segundos.</li>
    </ul>
  </section>
  <section class="card">
    <h2>2. Gestión de Aula en Red Local (TCOS-NG)</h2>
    <ul>
      <li>Abra <strong>TcosMonitor</strong> (<em>Aula y Administración TIC</em>) en el equipo docente y <strong>TcosConfig</strong> si desea preparar imágenes de arranque por red (PXE) para ordenadores sin disco.</li>
      <li>Desde TcosMonitor puede descubrir los equipos del aula, lanzar <strong>EducamosCLM</strong> simultáneamente en todos los pupitres, enviar apuntes por HTTP local o bloquear temporalmente ratón y pantalla durante explicaciones.</li>
    </ul>
  </section>
  <section class="card">
    <h2>3. DNIe, Certificados FNMT, Cl@ve y AutoFirma en Linux</h2>
    <ol>
      <li><strong>DNI electrónico (DNIe):</strong> El servicio de tarjetas inteligentes (<code>pcscd</code>) y el módulo PKCS#11 de OpenSC (<code>/usr/lib/x86_64-linux-gnu/opensc-pkcs11.so</code>) vienen preconfigurados en Firefox mediante <code>p11-kit</code>. Conecte el lector e inserte el DNIe antes de entrar a EducamosCLM o Sede JCCM.</li>
      <li><strong>Certificado Software FNMT (.p12 / .pfx):</strong> En Firefox abra <em>Ajustes → Privacidad y seguridad → Certificados → Ver certificados → Sus certificados → Importar</em> y seleccione su copia <code>.p12</code>. Importe también los certificados raíz de la FNMT en la pestaña <em>Autoridades</em> si una sede lo solicita.</li>
      <li><strong>Firma de PDF en local:</strong> Dispone de <strong>Sinadura</strong> preinstalado en <em>Molinux Clásico / Oficina</em>.</li>
      <li><strong>AutoFirma (para trámites en sedes electrónicas):</strong> Cuando necesite firmar formularios web vía protocolo <code>autofirma://</code>, descargue el paquete oficial <code>AutoFirma_*.deb</code> desde el Portal de Administración Electrónica del Gobierno de España, instálelo con doble clic o <code>sudo apt install ./AutoFirma_*.deb</code> y reinicie Firefox para asociar su almacén de certificados.</li>
    </ol>
  </section>
  {FOOTER_NAV}
</body>
</html>
"""

ADMIN_MANUAL_HTML = f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>Manual de Dirección y Responsables TIC — Molinux 7.0 «Cervantes»</title>
  {BASE_CSS}
</head>
<body>
  <header>
    <h1>Manual de Dirección y Responsables TIC — Molinux 7.0 «Cervantes»</h1>
    <p>Despliegue masivo de carros de portátiles, clonado sin errores, seguridad anti-malware/anti-sabotaje y modo protegido</p>
  </header>
  {DISCLAIMER_HTML}
  <section class="card">
    <h2>1. Despliegue Masivo y Sin Dolores de Cabeza (Molinux Fleet)</h2>
    <p>Utilice <strong>Molinux Fleet</strong> (menú <em>Aula y Administración TIC</em>) o su CLI root <code>molinux-fleet-ctl</code> antes y después de clonar discos con Clonezilla / <code>partclone</code>:</p>
    <ol>
      <li><strong>Wi-Fi Corporativa 802.1X / WPA-PSK previa al clonado:</strong> En la pestaña <em>Wi-Fi Escolar</em> cree el perfil del centro. Molinux Fleet genera el fichero <code>/etc/NetworkManager/system-connections/molinux-*.nmconnection</code> de forma atómica con permisos estrictos <code>0600</code> (requisito indispensable de NetworkManager) y recarga la configuración.</li>
      <li><strong>Renombrado automático post-clonado por MAC:</strong> Rellene <code>/etc/molinux-fleet/mac_map.csv</code> con formato <code>MAC;Hostname;Aula</code> (ej. <code>52:54:00:12:34:56;portatil-aula1-01;Aula1</code>). Al arrancar cada portátil clonado, el servicio <code>molinux-fleet-provision.service</code> compara su MAC real, cambia el nombre del equipo y sincroniza automáticamente <code>/etc/hosts</code> (evitando bloqueos de <code>sudo</code>).</li>
      <li><strong>Gestión remota con Ansible y actualizaciones automáticas:</strong> Exporte <code>hosts.ini</code> desde la pestaña <em>Clonado y Ansible</em>. Además, <code>unattended-upgrades</code> viene preparado para parches críticos de seguridad.</li>
      <li><strong>Diagnóstico de entrega:</strong> En la pestaña <em>Seguridad y Diagnóstico</em> o con <code>molinux-fleet-ctl diagnose</code> compruebe de un vistazo interfaces, DNS, alcance HTTPS a EducamosCLM, <code>ufw</code>, endurecimiento sysctl, lector DNIe <code>pcscd</code> y estado del modo protegido.</li>
    </ol>
  </section>
  <section class="card">
    <h2>2. Protecciones Anti-Malware y Anti-Sabotaje de Alumnado</h2>
    <ul>
      <li><strong>Endurecimiento de Kernel (<code>/etc/sysctl.d/90-molinux-hardening.conf</code>):</strong> Restringe lectura de punteros y logs de kernel (<code>kptr_restrict=2</code>, <code>dmesg_restrict=1</code>), desactiva eBPF sin privilegios (<code>unprivileged_bpf_disabled=1</code>) y bloquea inyección/depuración entre procesos de otros usuarios (<code>yama.ptrace_scope=2</code>), frenando intentos de búsqueda o explotación de vulnerabilidades locales.</li>
      <li><strong>Pendrives USB seguros (<code>/etc/udisks2/mount_options.conf</code>):</strong> Los dispositivos USB montados por usuarios se montan por defecto con <code>nosuid,nodev,noexec</code> para impedir la ejecución directa de binarios maliciosos desde memorias externas.</li>
      <li><strong>Bloqueo Polkit (<code>/etc/polkit-1/rules.d/50-molinux-school-lockdown.rules</code>):</strong> Los usuarios sin permisos de administración (cuentas estándar de alumnado fuera del grupo <code>sudo</code>/<code>adm</code>) no pueden alterar perfiles Wi-Fi de centro, montar particiones internas del sistema ni cambiar la hora o nombre del equipo.</li>
      <li><strong>Cortafuegos UFW activo por defecto + ClamAV bajo demanda + Bloqueo USB estricto:</strong> El tráfico entrante no solicitado se bloquea con <code>ufw</code>. Desde la pestaña <em>Seguridad y Diagnóstico</em> de Molinux Fleet el coordinador puede deshabilitar completamente el almacenamiento USB masivo (<code>usb-storage</code>/<code>uas</code>) para exámenes, activar el bloqueo de consola GNOME o lanzar un análisis antimalware con <code>clamscan</code> sin consumir RAM en segundo plano.</li>
      <li><strong>Perfiles separados (Alumnado vs. Profesorado vs. Dirección/TIC):</strong> Durante la instalación con Calamares la cuenta inicial dispone de permisos de administración para configurar el equipo. A continuación, en la pestaña <em>Seguridad y Diagnóstico</em> de <strong>Molinux Fleet</strong> (o con <code>sudo molinux-fleet-ctl apply-role --user alumno --role student --create</code>) el centro crea o configura cuentas estándar de alumnado sin grupo <code>sudo</code>, impidiendo ejecutar herramientas con <code>pkexec</code> y ocultando de su menú las aplicaciones y manuales de Profesorado/Dirección.</li>
    </ul>
  </section>
  <section class="card">
    <h2>3. Modo Protegido Amnésico con Contraseña y Particiones Persistentes (<code>molinux-freeze</code>)</h2>
    <p>Herramienta <strong>opcional y desactivada por defecto</strong> para equipos públicos, bibliotecas o portátiles de préstamo:</p>
    <ul>
      <li>Permite congelar el sistema raíz mediante <strong>OverlayFS en el arranque</strong> (<code>initramfs-tools</code>) protegido por contraseña PBKDF2-HMAC-SHA256.</li>
      <li>Cualquier virus instalado, archivo borrado o ajuste alterado por un alumno desaparece al reiniciar.</li>
      <li>Soporta asignar <strong>particiones persistentes por UUID o carpetas excluidas</strong> (ej. <code>/datos</code> o <code>/home/profesor</code>) que sobreviven a los reinicios, y contador de <em>reinicios en modo mantenimiento</em> para aplicar actualizaciones cómodamente.</li>
    </ul>
  </section>
  <section class="card">
    <h2>4. Control Parental y Horarios (Nanny NG)</h2>
    <p>Mediante <code>nanny-admin-console</code> y <code>nanny-ng</code> la dirección o familias pueden restringir horarios de sesión o bloquear categorías web mediante reglas nativas en <code>nftables</code>.</p>
  </section>
  {FOOTER_NAV}
</body>
</html>
"""


def resolve_entities(text: str) -> str:
    text = re.sub(r"<!DOCTYPE.*?\]>", "", text, flags=re.S)
    replacements = {
        "&project-name;": "Proyecto Histórico Molinux",
        "&distro-name;": "Molinux",
        "&distro-codename;": "merlin / Cervantes",
        "&distro-zone;": "Castilla-La Mancha",
        "&distro-version;": "6.2 «Merlín» (Archivo Histórico en Molinux 7.0)",
        "&distro-administration;": "JCCM (archivo histórico 2005–2011)",
        "&distro-web;": "https://educacion.castillalamancha.es/educamosclm",
        "&ubuntu-web;": "https://ubuntu.com/",
        "&gnome;": "https://www.gnome.org/",
        "&kde;": "https://kde.org/",
        "&ooo;": "https://www.libreoffice.org/",
    }
    for k, v in replacements.items():
        text = text.replace(k, html.escape(v))
    text = re.sub(
        r'<ulink\s+url="https?://[^"]*(?:molinux\.info|ceslcam|formados\.|ubuntulinux\.org)[^"]*"[^>]*>(.*?)</ulink>',
        r"\1",
        text,
        flags=re.S | re.I,
    )
    return text


def render_docbook_to_html(title: str, xml_text: str, out_path: Path) -> None:
    cleaned = resolve_entities(xml_text)
    cleaned = re.sub(r"<\?xml[^>]*\?>", "", cleaned)
    cleaned = re.sub(r'<ulink\s+url="([^"]+)"[^>]*>(.*?)</ulink>', r'<a href="\1">\2</a>', cleaned, flags=re.S)
    cleaned = re.sub(r"<sect[123][^>]*>\s*<title>(.*?)</title>", r"<h2>\1</h2>", cleaned, flags=re.S)
    cleaned = re.sub(r"<title>(.*?)</title>", r"<h1>\1</h1>", cleaned, flags=re.S)
    cleaned = re.sub(r"<subtitle>(.*?)</subtitle>", r'<p class="subtitle">\1</p>', cleaned, flags=re.S)
    cleaned = cleaned.replace("<itemizedlist>", "<ul>").replace("</itemizedlist>", "</ul>")
    cleaned = cleaned.replace("<orderedlist>", "<ol>").replace("</orderedlist>", "</ol>")
    cleaned = cleaned.replace("<listitem>", "<li>").replace("</listitem>", "</li>")
    cleaned = re.sub(r"<para[^>]*>", "<p>", cleaned).replace("</para>", "</p>")
    cleaned = re.sub(r"<application>(.*?)</application>", r"<strong>\1</strong>", cleaned)
    cleaned = re.sub(
        r"</?(?:article|sect[123]|inlinemediaobject|imageobject|mediaobject|imagedata|screen|userinput|command|filename|guimenu|guimenuitem|guibutton)[^>]*>",
        "",
        cleaned,
    )

    doc = f"""<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>{html.escape(title)}</title>
  {BASE_CSS}
</head>
<body>
  <header>
    <h1>{html.escape(title)}</h1>
    <p>Preservación Histórica de Molinux (2005–2011) en Molinux 7.0 «Cervantes» (oneypi · GPL-3.0)</p>
  </header>
  {DISCLAIMER_HTML}
  {cleaned}
  {FOOTER_NAV}
</body>
</html>
"""
    out_path.parent.mkdir(parents=True, exist_ok=True)
    out_path.write_text(doc, encoding="utf-8")


def main() -> int:
    repo = Path(sys.argv[1])
    out_dir = Path(sys.argv[2])
    out_dir.mkdir(parents=True, exist_ok=True)

    (out_dir / "guia-estudiante.html").write_text(STUDENT_GUIDE_HTML, encoding="utf-8")
    (out_dir / "manual-profesorado.html").write_text(TEACHER_MANUAL_HTML, encoding="utf-8")
    (out_dir / "manual-direccion-tic.html").write_text(ADMIN_MANUAL_HTML, encoding="utf-8")

    about_xml = (repo / "assets/molinux-docs/about-molinux/C/about-molinux.xml").read_text(encoding="utf-8", errors="replace")
    render_docbook_to_html(
        "Acerca de Molinux y Créditos Históricos (Archivo 2005–2011)",
        about_xml,
        out_dir / "about-molinux.html",
    )

    recipes_dir = repo / "assets/molinux-docs/recipes/C"
    fragments = []
    if recipes_dir.is_dir():
        for xml_file in sorted(recipes_dir.rglob("*.xml")):
            fragments.append(f"<section><h2>{html.escape(xml_file.stem)}</h2>\n" + xml_file.read_text(encoding="utf-8", errors="replace") + "</section>")
    render_docbook_to_html(
        "Recetas Clásicas de Molinux (Archivo Histórico)",
        "\n".join(fragments) or "<p>Documentación clásica de Molinux.</p>",
        out_dir / "recipes.html",
    )
    print(f"Rendered Molinux HTML docs into {out_dir}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
