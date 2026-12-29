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

    def test_icon_precedence(self):
        tables = ([("Child", "direct", [1])], [("Parent", "family", [2])],
                  [("service", "gear", [3]), ("fallback", "point", [4])])
        pick = compare["pick_icon"]
        self.assertEqual(pick(tables, ["Child", "Parent"], False)[0], "direct")
        self.assertEqual(pick(tables, ["Other", "Parent"], False)[0], "family")
        self.assertEqual(pick(tables, ["Other"], True)[0], "gear")
        self.assertEqual(pick(tables, ["Other"], False)[0], "point")

    def test_unparsed_property_is_reported(self):
        with self.assertRaises(ValueError):
            compare["local"]("class!(X [] {\nprop Unknown: future;\n})")


if __name__ == "__main__":
    unittest.main()
