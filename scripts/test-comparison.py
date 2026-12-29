"""Regression tests for the offline schema comparison."""
import runpy
import unittest
from pathlib import Path

compare = runpy.run_path(str(Path(__file__).with_name("compare-classes.py")))


class CompareTests(unittest.TestCase):
    def test_declarations(self):
        name, parent, tags, members, props = compare["local"]('''class!(Example: Object [Service] {
            prop Value: Primitive float in "Data" [Hidden] (None None) [save load];
            fn Start() -> Primitive null [] (None);
            event Done() [] (None);
            callback OnClose() -> Group Tuple [] (None);
        })''')
        self.assertEqual((name, parent, tags), ("Example", "Object", ["Service"]))
        self.assertEqual(members, {"Property.Value", "Function.Start", "Event.Done", "Callback.OnClose"})
        remote = {"Members": [{"MemberType": "Property", "Name": "Value", "Category": "Data",
                  "ValueType": {"Category": "Primitive", "Name": "float"}, "Tags": ["Hidden"],
                  "Serialization": {"CanSave": True, "CanLoad": True}}]}
        self.assertEqual(props, compare["reference"](remote)[1])

    def test_unparsed_property_is_reported(self):
        with self.assertRaises(ValueError):
            compare["local"]("class!(X [] {\nprop Unknown: future;\n})")


if __name__ == "__main__":
    unittest.main()
