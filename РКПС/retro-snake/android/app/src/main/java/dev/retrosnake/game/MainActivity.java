package dev.retrosnake.game;

import android.app.Activity;
import android.graphics.Canvas;
import android.graphics.Paint;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

public final class MainActivity extends Activity {
    static { System.loadLibrary("retro_snake"); }

    private static native void nativeReset(int seed);
    private static native void nativeTick(int direction);
    private static native int nativeTile(int x, int y);
    private static native int nativeScore();
    private static native int nativePhase();
    private static native int nativePointerBits();

    private final Handler handler = new Handler(Looper.getMainLooper());
    private boolean started;
    private boolean running;
    private int direction = -1;
    private BoardView board;
    private TextView status;
    private Button start;
    private Button pause;
    private final Runnable frame = new Runnable() {
        @Override public void run() {
            if (!running) return;
            nativeTick(direction);
            direction = -1;
            if (nativePhase() != 0) running = false;
            repaint();
            if (running) handler.postDelayed(this, 135);
        }
    };

    @Override public void onCreate(Bundle state) {
        super.onCreate(state);
        nativeReset((int) System.nanoTime());
        LinearLayout content = new LinearLayout(this);
        content.setOrientation(LinearLayout.VERTICAL);
        content.setGravity(Gravity.CENTER_HORIZONTAL);
        content.setPadding(dp(14), dp(12), dp(14), dp(12));
        content.setBackgroundColor(0xff101613);

        TextView title = new TextView(this);
        title.setText("RETRO SNAKE");
        title.setTextSize(28);
        title.setTextColor(0xffc6fc83);
        content.addView(title);

        status = new TextView(this);
        status.setTextSize(16);
        status.setTextColor(0xffd9e9d5);
        content.addView(status);
        board = new BoardView();
        content.addView(board, new LinearLayout.LayoutParams(-1, 0, 1));

        LinearLayout actions = row();
        start = button("Начать", () -> {
            nativeReset((int) System.nanoTime());
            started = true;
            setRunning(true);
        });
        pause = button("Пауза", () -> setRunning(!running));
        actions.addView(start);
        actions.addView(pause);
        content.addView(actions);

        LinearLayout control = row();
        control.addView(directionButton("←", "Влево", 3));
        control.addView(directionButton("↑", "Вверх", 0));
        control.addView(directionButton("↓", "Вниз", 2));
        control.addView(directionButton("→", "Вправо", 1));
        content.addView(control);
        setContentView(content);
        repaint();
    }

    private LinearLayout row() {
        LinearLayout layout = new LinearLayout(this);
        layout.setGravity(Gravity.CENTER);
        return layout;
    }

    private int dp(float value) {
        return Math.round(getResources().getDisplayMetrics().density * value);
    }

    private Button button(String label, Runnable action) {
        Button button = new Button(this);
        button.setText(label);
        button.setAllCaps(false);
        button.setMinWidth(0);
        button.setMinimumWidth(0);
        button.setOnClickListener(view -> action.run());
        return button;
    }

    private Button directionButton(String glyph, String label, int value) {
        Button button = button(glyph, () -> { if (running) direction = value; });
        button.setContentDescription(label);
        button.setWidth(dp(49));
        return button;
    }

    private void setRunning(boolean value) {
        running = value;
        direction = -1;
        handler.removeCallbacks(frame);
        if (running) handler.postDelayed(frame, 135);
        repaint();
    }

    @Override protected void onPause() {
        if (running) setRunning(false);
        super.onPause();
    }

    private void repaint() {
        int phase = nativePhase();
        String label = phase == 1 ? "Игра окончена" : phase == 2 ? "Победа"
                : running ? "Игра идёт" : started ? "Пауза" : "Готово";
        status.setText("Счёт: " + nativeScore() + "  ·  " + nativePointerBits()
                + " bit  ·  " + label);
        start.setText(started ? "Заново" : "Начать");
        pause.setText(running ? "Пауза" : "Продолжить");
        pause.setEnabled(started && phase == 0);
        board.invalidate();
    }

    private final class BoardView extends View {
        private final Paint paint = new Paint();
        private final int[] colors = {0xff17241b, 0xff78b855, 0xffc6fc83, 0xffff7069};
        private float touchX;
        private float touchY;

        BoardView() {
            super(MainActivity.this);
            setContentDescription("Игровое поле 16 на 16. Управление свайпами или кнопками.");
        }

        @Override protected void onDraw(Canvas canvas) {
            super.onDraw(canvas);
            float size = Math.min(getWidth(), getHeight());
            float cell = size / 16;
            float left = (getWidth() - size) / 2;
            float top = (getHeight() - size) / 2;
            for (int y = 0; y < 16; y++) {
                for (int x = 0; x < 16; x++) {
                    paint.setColor(colors[nativeTile(x, y)]);
                    canvas.drawRect(left + x * cell + 1, top + y * cell + 1,
                            left + (x + 1) * cell - 1, top + (y + 1) * cell - 1, paint);
                }
            }
        }

        @Override public boolean onTouchEvent(MotionEvent event) {
            if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
                touchX = event.getX();
                touchY = event.getY();
                return true;
            }
            if (event.getActionMasked() == MotionEvent.ACTION_UP) {
                float x = event.getX() - touchX;
                float y = event.getY() - touchY;
                if (running && Math.max(Math.abs(x), Math.abs(y)) >= dp(20)) {
                    direction = Math.abs(x) > Math.abs(y) ? (x > 0 ? 1 : 3) : (y > 0 ? 2 : 0);
                } else {
                    performClick();
                }
            }
            return true;
        }

        @Override public boolean performClick() {
            super.performClick();
            return true;
        }
    }
}
