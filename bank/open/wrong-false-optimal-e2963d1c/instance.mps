NAME faroptimal
ROWS
 N obj
 E l1
 E l2
 E r0
COLUMNS
 M1 'MARKER' 'INTORG'
 x l1 -1
 x r0 3
 y r0 -2
 z obj 1
 z r0 2.5
 b obj 100
 b r0 0.25
 M0 'MARKER' 'INTEND'
 v l1 67108864
 v l2 -1
 w l2 67108864
 w r0 1
RHS
 RHS r0 0.25
BOUNDS
 FR B x
 FR B y
 LO B z 0
 UP B z 3
 FR B v
 FR B w
 LO B b 0
 UP B b 1
ENDATA
