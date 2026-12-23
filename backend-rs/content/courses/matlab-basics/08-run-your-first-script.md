% Your first MATLAB script — edit it and press Run.
% Build a matrix, transpose it, and combine the two.

A = [1 2; 3 4];
B = A';            % transpose
C = A * B;         % matrix multiply

disp('A * A^T =')
disp(C)
fprintf('trace = %d\n', trace(C))   % sum of the diagonal

% Try it yourself:
%   1. Change A to a 3x3 matrix and re-run.
%   2. Compare C = A * B (matrix) with A .* B (element-wise) — why the error?
