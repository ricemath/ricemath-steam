      * Status kinds, region codes and detail flags of ricemath_steam.h.
      * A status is 0, or kind + 256 * (position + 1).
       01  RM-STEAM-CONSTANTS.
           05  RM-STEAM-OK              PIC S9(9) COMP-5 VALUE 0.
           05  RM-STEAM-INVALID-INPUT   PIC S9(9) COMP-5 VALUE 1.
           05  RM-STEAM-OUT-OF-RANGE    PIC S9(9) COMP-5 VALUE 2.
           05  RM-STEAM-NO-VALUE        PIC S9(9) COMP-5 VALUE 3.
           05  RM-STEAM-NULL-POINTER    PIC S9(9) COMP-5 VALUE 4.
           05  RM-STEAM-PANIC           PIC S9(9) COMP-5 VALUE 5.
           05  RM-STEAM-UNKNOWN-ERROR   PIC S9(9) COMP-5 VALUE 6.
           05  RM-STEAM-REGION-1        PIC S9(9) COMP-5 VALUE 1.
           05  RM-STEAM-REGION-2        PIC S9(9) COMP-5 VALUE 2.
           05  RM-STEAM-REGION-3        PIC S9(9) COMP-5 VALUE 3.
           05  RM-STEAM-REGION-5        PIC S9(9) COMP-5 VALUE 5.
           05  RM-STEAM-DETAIL-EXPECTED PIC S9(9) COMP-5 VALUE 1.
           05  RM-STEAM-DETAIL-FOUND    PIC S9(9) COMP-5 VALUE 2.
           05  RM-STEAM-DETAIL-INDEX    PIC S9(9) COMP-5 VALUE 4.
           05  RM-STEAM-DETAIL-EXPECTED-VALUE PIC S9(9) COMP-5 VALUE 8.
           05  RM-STEAM-DETAIL-FOUND-VALUE PIC S9(9) COMP-5 VALUE 16.
