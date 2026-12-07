# Sinadura & Java Hot Potatoes (Java 21 + amd64 Ports)

- **Sinadura (`sinaduraDesktop 2.1.0`):**
  - Extraído el instalador IzPack (`pack-sinadura`) a runtime limpio sin IzPack ni librerías `x86` de 32 bits.
  - Enlazado contra `swt4` nativo de Ubuntu 26.04 (`libswt-gtk-4-java` + `libswt-cairo-gtk-4-jni`) bajo OpenJDK 21.
  - `resources/preferences/hardware-preferences.csv` actualizado a `/usr/lib/x86_64-linux-gnu/opensc-pkcs11.so` para compatibilidad real con **DNIe** y certificados en Castilla-La Mancha.
  - Estado y almacenes JKS copiados por usuario en `${XDG_DATA_HOME:-$HOME/.local/share}/sinadura/`.

- **Java Hot Potatoes (`hotpot6.jar 6.1.0.2`):**
  - Reemplazado el antiguo lanzador bash de 2010 (que borraba `~/Library` y usaba ficheros temporales inseguros `/tmp/_temporal`) por `bin/javahotpot`, aislando preferencias en `${XDG_CONFIG_HOME:-$HOME/.config}/javahotpot/` manteniendo intacta la configuración `espanol6.cfg` y `JHP6Spanish.xml`.
