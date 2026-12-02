import re

test_line = '???.### 1,1,3'

data, groupings = test_line.split(' ', 1)
groupings = groupings.split(',')

data_sections = data.split('.')

