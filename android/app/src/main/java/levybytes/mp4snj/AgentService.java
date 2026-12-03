// Agents on the phone or tablet: MCP 2026-07-28 for an agent's app the person allowed to use MP4 Split
// N Join (the permission levybytes.mp4snj.permission.SPLIT_AND_JOIN, which Android asks the
// person about), bound on demand: no port, no listener, nothing running between bindings.
//
// Each message is one JSON-RPC message, its UTF-8 bytes in "rpc" with "bindingVersion" 1, to this
// service's Messenger and back to the caller's own (replyTo). The caller is who Android says sent the
// message (sendingUid), checked for the permission at every message and every reply; nothing a
// message says about itself is believed. Each caller's Messenger is a channel of its own, which the
// program serves with an app without a window (source/android/agents.rs), as --mcp does on Windows
// and Linux; a channel closes when its caller's app goes or the last caller unbinds.
package levybytes.mp4snj;

import android.app.Service;
import android.content.Context;
import android.content.Intent;
import android.content.pm.PackageManager;
import android.os.Bundle;
import android.os.Handler;
import android.os.IBinder;
import android.os.Looper;
import android.os.Message;
import android.os.Messenger;
import android.os.RemoteException;

import java.nio.ByteBuffer;
import java.nio.charset.CharacterCodingException;
import java.nio.charset.CodingErrorAction;
import java.nio.charset.StandardCharsets;
import java.util.HashMap;
import java.util.Map;
import java.util.Objects;

public final class AgentService extends Service {
    static final int WHAT = 1;
    static final int BINDING = 1;
    /** The most a message may hold, in bytes, each way (a reply over it is refused by the program). */
    static final int MOST_IN = 128 * 1024;
    static final int MOST_OUT = 256 * 1024;
    /** Channels open at once, in all and for one app. */
    private static final int CHANNELS = 16;
    private static final int PER_APP = 8;

    private static final Handler MAIN = new Handler(Looper.getMainLooper());
    // the channels, by caller and by the program's number for them; touched on the main thread only
    private static final Map<Key, Channel> BY_CALLER = new HashMap<>();
    private static final Map<Long, Channel> BY_NUMBER = new HashMap<>();

    private final Messenger messenger = new Messenger(new Handler(Looper.getMainLooper(), this::accept));

    /** A new channel in the program; its number. */
    private static native long open();

    /** One message of a channel to the program, which answers through reply(). */
    private static native void post(long channel, String rpc);

    /** The channel is done: its requests are stopped and its app without a window ends. */
    private static native void close(long channel);

    /** The program's answer, or a notification, for a channel's caller; from any thread. */
    static void reply(long channel, String rpc) {
        MAIN.post(() -> {
            Channel c = BY_NUMBER.get(channel);
            if (c != null) {
                c.send(rpc);
            }
        });
    }

    @Override
    public void onCreate() {
        super.onCreate();
        Docs.attach(this);
    }

    @Override
    public IBinder onBind(Intent intent) {
        return messenger.getBinder();
    }

    @Override
    public boolean onUnbind(Intent intent) {
        closeAll();
        return false;
    }

    @Override
    public void onDestroy() {
        closeAll();
        super.onDestroy();
    }

    private static boolean admitted(Context context, int uid) {
        return uid >= 0 && context.checkPermission(context.getPackageName() + ".permission.SPLIT_AND_JOIN", -1, uid) == PackageManager.PERMISSION_GRANTED;
    }

    private boolean accept(Message message) {
        // who sent it, as Android knows it, before anything else
        int uid = message.sendingUid;
        if (message.what != WHAT || message.replyTo == null || !admitted(this, uid)) {
            return true;
        }
        try {
            Bundle data = message.getData();
            if (data.getInt("bindingVersion", -1) != BINDING) {
                return true;
            }
            byte[] bytes = data.getByteArray("rpc");
            if (bytes == null || bytes.length > MOST_IN) {
                return true;
            }
            String rpc = StandardCharsets.UTF_8.newDecoder().onMalformedInput(CodingErrorAction.REPORT)
                    .onUnmappableCharacter(CodingErrorAction.REPORT).decode(ByteBuffer.wrap(bytes)).toString();
            Channel channel = channel(this, uid, message.replyTo);
            if (channel != null) {
                post(channel.number, rpc);
            }
        } catch (CharacterCodingException | RuntimeException e) {
            // a message that can't be read carries no request to answer
        }
        return true;
    }

    private static Channel channel(Context service, int uid, Messenger callback) {
        Key key = new Key(uid, callback.getBinder());
        Channel known = BY_CALLER.get(key);
        if (known != null) {
            return known;
        }
        long mine = BY_CALLER.keySet().stream().filter(k -> k.uid == uid).count();
        if (BY_CALLER.size() >= CHANNELS || mine >= PER_APP) {
            return null;
        }
        Channel channel = new Channel(service, key, callback, open());
        try {
            key.binder.linkToDeath(channel, 0);
        } catch (RemoteException e) {
            close(channel.number);
            return null;
        }
        BY_CALLER.put(key, channel);
        BY_NUMBER.put(channel.number, channel);
        return channel;
    }

    private static void retire(Channel channel) {
        if (BY_CALLER.remove(channel.key) == null) {
            return;
        }
        BY_NUMBER.remove(channel.number);
        close(channel.number);
        try {
            channel.key.binder.unlinkToDeath(channel, 0);
        } catch (RuntimeException e) {
            // its app is gone already
        }
    }

    private static void closeAll() {
        for (Channel channel : BY_CALLER.values().toArray(new Channel[0])) {
            retire(channel);
        }
    }

    private static final class Key {
        final int uid;
        final IBinder binder;

        Key(int uid, IBinder binder) {
            this.uid = uid;
            this.binder = binder;
        }

        @Override
        public boolean equals(Object other) {
            return other instanceof Key && ((Key) other).uid == uid && ((Key) other).binder == binder;
        }

        @Override
        public int hashCode() {
            return Objects.hash(uid, System.identityHashCode(binder));
        }
    }

    // A channel holds the service it came through, for its permission checks, and closes with it.
    private static final class Channel implements IBinder.DeathRecipient {
        final Context service;
        final Key key;
        final Messenger callback;
        final long number;

        Channel(Context service, Key key, Messenger callback, long number) {
            this.service = service;
            this.key = key;
            this.callback = callback;
            this.number = number;
        }

        @Override
        public void binderDied() {
            MAIN.post(() -> retire(this));
        }

        void send(String rpc) {
            // the permission can be taken back while a request runs: then nothing more is sent
            if (!admitted(service, key.uid)) {
                retire(this);
                return;
            }
            byte[] bytes = rpc.getBytes(StandardCharsets.UTF_8);
            if (bytes.length > MOST_OUT) {
                retire(this);
                return;
            }
            Message message = Message.obtain(null, WHAT);
            Bundle data = new Bundle();
            data.putInt("bindingVersion", BINDING);
            data.putByteArray("rpc", bytes);
            message.setData(data);
            try {
                callback.send(message);
            } catch (RemoteException e) {
                retire(this);
            }
        }
    }
}
