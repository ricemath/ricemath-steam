package com.ricemath.steam;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicReference;

/** Four threads call the library at once and get the results of a single thread. */
public final class ThreadTest {
    private ThreadTest() {
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        State want = Steam.region1(3.0, 300.0);
        double wantSat = Steam.saturationPressure(400.0);
        AtomicReference<Throwable> failure = new AtomicReference<>();
        List<Thread> threads = new ArrayList<>();
        for (int i = 0; i < 4; i++) {
            Thread t = new Thread(() -> {
                try {
                    for (int n = 0; n < 2000; n++) {
                        Check.require(Steam.region1(3.0, 300.0).equals(want), "state differs");
                        Check.require(Steam.saturationPressure(400.0) == wantSat, "saturation differs");
                        try {
                            Steam.region1(-1.0, 300.0);
                            throw new AssertionError("no error");
                        } catch (SteamException e) {
                            Check.require(e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("p"), "error differs");
                        }
                    }
                } catch (Throwable e) {
                    failure.compareAndSet(null, e);
                }
            });
            threads.add(t);
            t.start();
        }
        for (Thread t : threads) {
            t.join();
        }
        Check.require(failure.get() == null, "thread failed: " + failure.get());
        System.out.println("ThreadTest ok: 4 threads");
    }
}
