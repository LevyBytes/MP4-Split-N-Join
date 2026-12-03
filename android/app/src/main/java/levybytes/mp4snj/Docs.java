// What the program asks of Android in any part of the app, the window (MainActivity) or agents
// (AgentService), with the application's context: the documents and folders Android's picker gave
// or an agent's app shared, and Check for updates' one request. source/android/jvm.rs calls these
// static methods; start() hands the program this class and the app's own folder first.
package levybytes.mp4snj;

import android.content.ContentResolver;
import android.content.Context;
import android.database.Cursor;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.provider.DocumentsContract;
import android.provider.OpenableColumns;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.net.URL;
import java.nio.charset.StandardCharsets;
import java.util.List;

import javax.net.ssl.HttpsURLConnection;

public final class Docs {
    static {
        System.loadLibrary("mp4splitnjoin");
    }

    private static volatile ContentResolver resolver;
    private static volatile String lastError = "";

    private Docs() {
    }

    /** The program learns this class and the app's own folder, once a process. */
    private static native void start(String files);

    /** The window draws a frame: something came for it while it was idle. */
    static native void wake();

    /** Screen readers: the view the window is drawn in, for AccessKit's adapter (source/android/access.rs). */
    static native void accessibility(android.view.View host);

    /** Called by each part of the app before the program runs in it. */
    static synchronized void attach(Context context) {
        if (resolver == null) {
            Context app = context.getApplicationContext();
            resolver = app.getContentResolver();
            start(app.getFilesDir().getAbsolutePath());
        }
    }

    static void failed(String why) {
        lastError = why;
    }

    public static String lastError() {
        return lastError;
    }

    /** A new descriptor for the document `uri`, opened as `mode` says; -1 when it can't be. */
    public static int openFd(String uri, String mode) {
        try (ParcelFileDescriptor file = resolver.openFileDescriptor(Uri.parse(uri), mode)) {
            if (file == null) {
                lastError = "no file for " + uri;
                return -1;
            }
            return file.detachFd();
        } catch (Exception e) {
            lastError = e.toString();
            return -1;
        }
    }

    /** The document's name, as the files app shows it. */
    public static String name(String uri) {
        try (Cursor c = resolver.query(Uri.parse(uri), new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            if (c != null && c.moveToFirst()) {
                return c.getString(c.getColumnIndexOrThrow(OpenableColumns.DISPLAY_NAME));
            }
        } catch (Exception e) {
            lastError = e.toString();
        }
        return "";
    }

    /** Whether the document `uri` is there and the app may read it. */
    public static boolean exists(String uri) {
        try (Cursor c = resolver.query(Uri.parse(uri), new String[] {OpenableColumns.DISPLAY_NAME}, null, null, null)) {
            return c != null && c.moveToFirst();
        } catch (Exception e) {
            lastError = e.toString();
            return false;
        }
    }

    /** The document named `name` in the folder `tree`, or null. */
    public static String child(String tree, String name) {
        Uri folder = Uri.parse(tree);
        Uri children = DocumentsContract.buildChildDocumentsUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder));
        String[] columns = {DocumentsContract.Document.COLUMN_DOCUMENT_ID, DocumentsContract.Document.COLUMN_DISPLAY_NAME};
        try (Cursor c = resolver.query(children, columns, null, null, null)) {
            while (c != null && c.moveToNext()) {
                if (name.equals(c.getString(1))) {
                    return DocumentsContract.buildDocumentUriUsingTree(folder, c.getString(0)).toString();
                }
            }
        } catch (Exception e) {
            lastError = e.toString();
        }
        return null;
    }

    /** A new document named `name` of type `mime` in the folder `tree`, or null. */
    public static String createChild(String tree, String name, String mime) {
        Uri folder = Uri.parse(tree);
        Uri parent = DocumentsContract.buildDocumentUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder));
        try {
            Uri made = DocumentsContract.createDocument(resolver, parent, mime, name);
            if (made == null) {
                lastError = "the folder did not make " + name;
                return null;
            }
            return made.toString();
        } catch (Exception e) {
            lastError = e.toString();
            return null;
        }
    }

    public static boolean delete(String uri) {
        try {
            return DocumentsContract.deleteDocument(resolver, Uri.parse(uri));
        } catch (Exception e) {
            lastError = e.toString();
            return false;
        }
    }

    /** The provider's own id of the document `uri`, or null. */
    public static String documentId(String uri) {
        try {
            return DocumentsContract.getDocumentId(Uri.parse(uri));
        } catch (Exception e) {
            return null;
        }
    }

    /** Whether `uri` names a folder (a tree), not one document. */
    public static boolean isTree(String uri) {
        try {
            // tree/<folder>, not tree/<folder>/document/<document>
            List<String> path = Uri.parse(uri).getPathSegments();
            return path.size() == 2 && "tree".equals(path.get(0));
        } catch (Exception e) {
            return false;
        }
    }

    /** The name of the folder `tree`. */
    public static String treeName(String tree) {
        Uri folder = Uri.parse(tree);
        try {
            return name(DocumentsContract.buildDocumentUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder)).toString());
        } catch (Exception e) {
            lastError = e.toString();
            return "";
        }
    }

    /**
     * Check for updates' request: a GET of `url` over HTTPS, its certificate checked by Android;
     * the status and the answer (at most `limit` bytes), or "0" and what went wrong.
     */
    public static String[] fetch(String url, String agent, int limit, int timeout) {
        HttpsURLConnection http = null;
        try {
            http = (HttpsURLConnection) new URL(url).openConnection();
            http.setConnectTimeout(timeout);
            http.setReadTimeout(timeout);
            http.setRequestProperty("User-Agent", agent);
            http.setRequestProperty("Accept", "application/vnd.github+json");
            http.setRequestProperty("X-GitHub-Api-Version", "2022-11-28");
            int status = http.getResponseCode();
            if (status != 200) {
                return new String[] {String.valueOf(status), ""};
            }
            ByteArrayOutputStream body = new ByteArrayOutputStream();
            try (InputStream in = http.getInputStream()) {
                byte[] chunk = new byte[8192];
                int n;
                while ((n = in.read(chunk)) > 0) {
                    if (body.size() + n > limit) {
                        return new String[] {"0", "GitHub's answer is longer than " + limit + " bytes"};
                    }
                    body.write(chunk, 0, n);
                }
            }
            return new String[] {"200", new String(body.toByteArray(), StandardCharsets.UTF_8)};
        } catch (Exception e) {
            return new String[] {"0", e.toString()};
        } finally {
            if (http != null) {
                http.disconnect();
            }
        }
    }
}
