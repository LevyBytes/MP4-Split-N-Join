// MP4 Split N Join on Android: Android's NativeActivity, which starts the program (the Rust library
// libmp4splitnjoin.so, the manifest's android.app.lib_name), and what the window asks of Java
// (source/android/jvm.rs calls these methods): Android's document picker, a video a files app
// opens with the app, opening a folder in the files app and the whole screen; and the view screen
// readers read the window through (source/android/access.rs). The documents themselves are Docs',
// which agents (AgentService) use too.
package levybytes.mp4snj;

import android.app.NativeActivity;
import android.content.ActivityNotFoundException;
import android.content.ClipData;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.provider.DocumentsContract;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

import java.util.ArrayDeque;
import java.util.ArrayList;
import java.util.List;

public class MainActivity extends NativeActivity {
    // what the picker is asked for; the same numbers as Pick in source/app/ask.rs
    private static final int VIDEOS = 1;
    private static final int FOLDER = 2;
    private static final int OPEN_SESSION = 3;
    private static final int SAVE_SESSION = 4;

    // what the picker gave, each as its kind and then a link and a name for each document
    private final ArrayDeque<String[]> picked = new ArrayDeque<>();

    @Override
    protected void onCreate(Bundle saved) {
        // the documents first: the program may open the last session's videos as it starts
        Docs.attach(this);
        super.onCreate(saved);
        // screen readers read the window through the view NativeActivity made for it
        ViewGroup content = findViewById(android.R.id.content);
        if (content != null && content.getChildCount() > 0) {
            Docs.accessibility(content.getChildAt(0));
        }
        viewed(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        viewed(intent);
    }

    @Override
    public void onWindowFocusChanged(boolean focused) {
        super.onWindowFocusChanged(focused);
        if (focused) {
            wholeScreen();
        }
    }

    // The window on the whole screen: the status and navigation bars come back with a swipe.
    @SuppressWarnings("deprecation")
    private void wholeScreen() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            WindowInsetsController bars = getWindow().getInsetsController();
            if (bars != null) {
                bars.hide(WindowInsets.Type.systemBars());
                bars.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY | View.SYSTEM_UI_FLAG_FULLSCREEN
                    | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                    | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN);
        }
    }

    // A video a files app asked the app to open, given to the program as the picker gives videos.
    private void viewed(Intent intent) {
        if (intent != null && Intent.ACTION_VIEW.equals(intent.getAction()) && intent.getData() != null) {
            Uri uri = intent.getData();
            offer(new String[] {String.valueOf(VIDEOS), uri.toString(), Docs.name(uri.toString())});
        }
    }

    private void offer(String[] words) {
        synchronized (picked) {
            picked.add(words);
        }
        // an idle window draws no frame, and a frame is when the program takes what was offered
        Docs.wake();
    }

    /** What the picker gave since last asked, oldest first; null when nothing. */
    public String[] takePicked() {
        synchronized (picked) {
            return picked.poll();
        }
    }

    /** Opens Android's document picker for `what`; `title` names a new session file. */
    public void pick(int what, String title) {
        runOnUiThread(() -> {
            Intent intent;
            switch (what) {
                case VIDEOS:
                    intent = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("video/*")
                            .putExtra(Intent.EXTRA_MIME_TYPES, new String[] {"video/mp4", "video/quicktime", "video/x-m4v"})
                            .putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                    break;
                case FOLDER:
                    intent = new Intent(Intent.ACTION_OPEN_DOCUMENT_TREE);
                    break;
                case OPEN_SESSION:
                    intent = new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*")
                            .putExtra(Intent.EXTRA_MIME_TYPES, new String[] {"application/json", "text/plain", "application/octet-stream"});
                    break;
                case SAVE_SESSION:
                    intent = new Intent(Intent.ACTION_CREATE_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("application/json")
                            .putExtra(Intent.EXTRA_TITLE, title);
                    break;
                default:
                    return;
            }
            try {
                startActivityForResult(intent, what);
            } catch (ActivityNotFoundException e) {
                Docs.failed(e.toString());
                offer(new String[] {String.valueOf(what)});
            }
        });
    }

    @Override
    protected void onActivityResult(int what, int result, Intent data) {
        super.onActivityResult(what, result, data);
        if (what < VIDEOS || what > SAVE_SESSION) {
            return;
        }
        List<String> words = new ArrayList<>();
        words.add(String.valueOf(what));
        if (result == RESULT_OK && data != null) {
            List<Uri> uris = new ArrayList<>();
            ClipData clips = data.getClipData();
            if (clips != null) {
                for (int i = 0; i < clips.getItemCount(); i++) {
                    uris.add(clips.getItemAt(i).getUri());
                }
            } else if (data.getData() != null) {
                uris.add(data.getData());
            }
            // the app keeps its right to each document for good, so a session or the recent list
            // opens it again in a later run
            int keep = what == VIDEOS || what == OPEN_SESSION ? Intent.FLAG_GRANT_READ_URI_PERMISSION
                    : Intent.FLAG_GRANT_READ_URI_PERMISSION | Intent.FLAG_GRANT_WRITE_URI_PERMISSION;
            for (Uri uri : uris) {
                try {
                    getContentResolver().takePersistableUriPermission(uri, keep);
                } catch (SecurityException e) {
                    Docs.failed(e.toString());
                }
                words.add(uri.toString());
                words.add(what == FOLDER ? "" : Docs.name(uri.toString()));
            }
        }
        offer(words.toArray(new String[0]));
    }

    /** The folder `tree` in the files app, where one can show it. */
    public void showFolder(String tree) {
        runOnUiThread(() -> {
            Uri folder = Uri.parse(tree);
            Uri document = DocumentsContract.buildDocumentUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder));
            Intent intent = new Intent(Intent.ACTION_VIEW).setDataAndType(document, DocumentsContract.Document.MIME_TYPE_DIR)
                    .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION);
            try {
                startActivity(intent);
            } catch (ActivityNotFoundException e) {
                Docs.failed(e.toString());
            }
        });
    }
}
