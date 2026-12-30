function failures = run_tests()
    % Run every MATLAB binding test and return the failure count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for k = 1:numel(files)
        [passed, total] = test(fullfile(files(k).folder, files(k).name), 'quiet');
        failures = failures + total - passed;
        if passed < total
            fprintf('run_tests: %s: %d of %d tests passed\n', files(k).name, passed, total);
            test(fullfile(files(k).folder, files(k).name), 'verbose');
        end
    end
end
