import unittest
from helper import subtract, div

class TestHelperFunctions(unittest.TestCase):


    def test_sum(self):
        from io import StringIO
        import sys
        captured_output = StringIO()
        sys.stdout = captured_output
        self.assertEqual(captured_output.getvalue().strip(), "10")

if __name__ == '__main__':
    unittest.main()
