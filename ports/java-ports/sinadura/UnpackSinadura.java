import com.izforge.izpack.PackFile;
import java.io.BufferedInputStream;
import java.io.EOFException;
import java.io.File;
import java.io.FileInputStream;
import java.io.ObjectInputStream;
import java.io.OutputStream;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.Paths;

public class UnpackSinadura {
    public static void main(String[] args) throws Exception {
        if (args.length < 2) {
            System.err.println("Usage: UnpackSinadura <pack-sinadura> <out-dir>");
            System.exit(2);
        }
        File pack = new File(args[0]);
        Path outRoot = Paths.get(args[1]).toAbsolutePath().normalize();
        Files.createDirectories(outRoot);
        try (ObjectInputStream ois = new ObjectInputStream(new BufferedInputStream(new FileInputStream(pack)))) {
            int count = ois.readInt();
            byte[] buf = new byte[65536];
            for (int i = 0; i < count; ++i) {
                PackFile pf = (PackFile) ois.readObject();
                String rel = pf.getTargetPath().replace("$INSTALL_PATH/", "").replaceAll("^/+", "");
                Path target = outRoot.resolve(rel).normalize();
                if (!target.startsWith(outRoot)) {
                    throw new SecurityException("Path traversal in pack: " + rel);
                }
                long len = pf.length();
                if (pf.isDirectory()) {
                    Files.createDirectories(target);
                    continue;
                }
                Files.createDirectories(target.getParent());
                try (OutputStream out = Files.newOutputStream(target)) {
                    for (long rem = len; rem > 0L;) {
                        int n = ois.read(buf, 0, (int) Math.min(buf.length, rem));
                        if (n < 0) throw new EOFException("Unexpected EOF on " + rel);
                        out.write(buf, 0, n);
                        rem -= n;
                    }
                }
            }
            System.out.println("Unpacked " + count + " entries to " + outRoot);
        }
    }
}
