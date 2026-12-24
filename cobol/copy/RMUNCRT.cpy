      * Uncertain calls (-U entries). Each _propagate function of
      * ricemath_steam_uncertain.h takes arrays by reference. Fill
      * RM-IN-VALUE-U and RM-IN-STD-DEV-U in the order of the plain
      * call (std_dev 0 is an exact input). Result i is RM-OUT-VALUE-U,
      * RM-OUT-STD-DEV-U and RM-OUT-NOTE-U (i). A note of 0 is nothing
      * to report: else kind = MOD(note, 256) (1 near_limit, 2
      * unavailable) and input = note / 256 (one-based, 0 for none).
      * The status of the call is 0 also for a note.
       01  RM-STEAM-IN-U.
           05  RM-IN-VALUE-U            USAGE COMP-2 OCCURS 4.
           05  RM-IN-STD-DEV-U          USAGE COMP-2 OCCURS 4.
       01  RM-STEAM-OUT-U.
           05  RM-OUT-VALUE-U           USAGE COMP-2 OCCURS 12.
           05  RM-OUT-STD-DEV-U         USAGE COMP-2 OCCURS 12.
           05  RM-OUT-NOTE-U            USAGE BINARY-LONG OCCURS 12.
       01  RM-STEAM-GRAD-U.
           05  RM-GRAD-U                USAGE COMP-2 OCCURS 48.
       01  RM-NOTE-KIND-U               USAGE BINARY-LONG.
       01  RM-NOTE-INPUT-U              USAGE BINARY-LONG.
       01  RM-NOTE-LEN-U                USAGE BINARY-LONG.
       01  RM-NOTE-PTR-U                USAGE POINTER.
      * rm_steam_note_text returns a static text ended by a NUL byte.
       01  RM-NOTE-TEXT-U               PIC X(80) BASED.
