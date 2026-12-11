package ewe.android.host.fixture;

import android.app.Activity;
import android.os.Bundle;
import android.view.Gravity;
import android.widget.Button;
import android.widget.LinearLayout;
import android.widget.TextView;

public final class HelloActivity extends Activity {
    @Override
    protected void onCreate(final Bundle state) {
        super.onCreate(state);

        final TextView greeting = new TextView(this);
        greeting.setId(R.id.greeting);
        greeting.setText("hello");

        final Button refresh = new Button(this);
        refresh.setId(R.id.refresh_greeting);
        refresh.setText("Refresh greeting");
        refresh.setAllCaps(false);
        refresh.setOnClickListener(view -> greeting.setText("hello after refresh"));

        final LinearLayout screen = new LinearLayout(this);
        screen.setOrientation(LinearLayout.VERTICAL);
        screen.setGravity(Gravity.CENTER);
        screen.addView(greeting);
        screen.addView(refresh);
        setContentView(screen);
    }
}
