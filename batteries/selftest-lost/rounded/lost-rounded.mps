NAME lost-rounded
ROWS
 N cost
 G demand
 E big
COLUMNS
 x cost 1000
 x demand 1
 v big 1
 w big -1
 MARKER 'MARKER' 'INTORG'
 b cost 1000
 b demand 1
 MARKER 'MARKER' 'INTEND'
RHS
 RHS demand 10.5
BOUNDS
 LO BND x 0
 UP BND x 100
 LO BND b 0
 UP BND b 3
 LO BND v 10000000000
 UP BND v 30000000000
 LO BND w 0
 UP BND w 30000000000
ENDATA
