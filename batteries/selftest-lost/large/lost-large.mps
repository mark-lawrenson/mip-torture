NAME lost-large
ROWS
 N cost
 G demand
COLUMNS
 x cost 1000
 x demand 1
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
ENDATA
